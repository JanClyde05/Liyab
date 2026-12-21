//! Source-level *learning* debugger. Interpret the actual syntax of a small synchronous
//! Rust sketch. No child processes, no hardware, no side effects. Fail closed at an
//! unsupported expression rather than pretending to run a radio or guessing a branch.
//! Each frame describes the effect of the marked line, not the instruction yet to run.

use crate::boards::Board;
use std::collections::BTreeMap;
use syn::spanned::Spanned;
use syn::{BinOp, Block, Expr, FnArg, Item, ItemFn, Lit, Pat, Stmt};

#[derive(Clone, Debug)]
pub struct Frame {
    pub line: usize,
    pub effect: String,
    pub locals: Vec<(String, String)>,
    pub stack: String,
    pub led: Option<bool>,
    pub ms: u64,
}

impl Frame {
    /// How many functions deep the program is at this operation: one in `main`, two in a
    /// function that `main` called.
    pub fn depth(&self) -> usize {
        self.stack.split(" > ").filter(|name| !name.is_empty()).count()
    }
}

#[derive(Default, Debug)]
pub struct Trace {
    pub frames: Vec<Frame>,
    pub end: String,
}

impl Trace {
    /// The operation a step over comes to from an operation: the next one that is not
    /// deeper. A function that is called from here is run through as one step, and the
    /// step ends on the line after the call. Where nothing is called, it is the next
    /// operation. At the last operation it stays there.
    pub fn over(&self, index: usize) -> usize {
        let Some(here) = self.frames.get(index) else {
            return self.frames.len().saturating_sub(1);
        };
        let depth = here.depth();
        self.frames[index + 1..]
            .iter()
            .position(|frame| frame.depth() <= depth)
            .map_or(self.frames.len() - 1, |ahead| index + 1 + ahead)
    }

    /// The operation a step out comes to: the first one back in the function that called
    /// this one. In `main`, which nothing called, it is the last operation there is.
    pub fn out(&self, index: usize) -> usize {
        let Some(here) = self.frames.get(index) else {
            return self.frames.len().saturating_sub(1);
        };
        let depth = here.depth();
        self.frames[index + 1..]
            .iter()
            .position(|frame| frame.depth() < depth)
            .map_or(self.frames.len() - 1, |ahead| index + 1 + ahead)
    }
}

#[derive(Clone, Debug)]
enum Value {
    Int(i64, u8),
    Bool(bool),
    Output(String),
    Input(String),
    Delay,
    Devices,
    /// The board, its light and its button, as the Liyab kit hands them out.
    KitBoard,
    KitLight,
    KitButton,
    /// A piece of text the kit knows: the name of the board, or of the sketch.
    Text(String),
    Unit,
}
use Value::*;
type Sim<T> = Result<T, String>;
impl Value {
    fn number(&self) -> Sim<i64> {
        if let Int(n, _) = self {
            Ok(*n)
        } else {
            Err("This operation needs an integer.".into())
        }
    }
    fn flag(&self) -> Sim<bool> {
        if let Bool(b) = self {
            Ok(*b)
        } else {
            Err("This condition needs true or false.".into())
        }
    }
    fn label(&self) -> String {
        match self {
            Int(n, _) => n.to_string(),
            Bool(b) => b.to_string(),
            Output(pin) => format!("out {pin}"),
            Input(pin) => format!("in {pin}"),
            Devices => "peripherals".into(),
            KitBoard => "board".into(),
            KitLight => "light".into(),
            KitButton => "button".into(),
            Text(text) => text.clone(),
            Delay => "timer".into(),
            Unit => "()".into(),
        }
    }
}

/// BOOT is sampled before executing the next numbered frame. A change at frame n
/// cannot rewrite an earlier branch on replay.
///
/// The sketch is read and run where there is room for it (`room`): reading follows every
/// bracket inwards, and so does running. One nested deeper than is read there is refused
/// in words.
pub fn trace(source: &str, board: &Board, input: &[(usize, bool)]) -> Sim<Trace> {
    if source.len() > 32_768 {
        return Err("Try a sketch under 32 KB in the simulator.".into());
    }
    if !crate::room::fits(source) {
        return Err("This sketch is nested deeper than the simulator follows.".into());
    }
    crate::room::with_room(|| trace_with_room(source, board, input))
        .unwrap_or_else(|| Err("The simulator could not start. Try again.".into()))
}

fn trace_with_room(source: &str, board: &Board, input: &[(usize, bool)]) -> Sim<Trace> {
    let file =
        syn::parse_file(source).map_err(|e| format!("Line {}: {e}", e.span().start().line))?;
    let mut funcs = BTreeMap::new();
    // What is named at the top of a sketch for the whole of it: `const BLINK_MS: u32 = 500;`.
    // A number or a true or false that is written out is known here; one that is worked
    // out from other things is not, and the run stops where it is first needed.
    let mut consts = BTreeMap::new();
    for item in &file.items {
        match item {
            Item::Fn(f) => {
                funcs.insert(f.sig.ident.to_string(), f);
            }
            Item::Const(named) => {
                let kind = match &*named.ty {
                    syn::Type::Path(path) => path.path.segments.last().map(|last| last.ident.to_string()),
                    _ => None,
                }
                .unwrap_or_default();
                let bits = match kind.trim_start_matches(['u', 'i']) {
                    "8" => 8,
                    "16" => 16,
                    "64" => 64,
                    _ => 32,
                };
                let written = match &*named.expr {
                    Expr::Lit(written) => Some((&written.lit, 1)),
                    Expr::Unary(minus) if matches!(minus.op, syn::UnOp::Neg(_)) => match &*minus.expr {
                        Expr::Lit(written) => Some((&written.lit, -1)),
                        _ => None,
                    },
                    _ => None,
                };
                let value = match written {
                    Some((Lit::Int(number), sign)) => number.base10_parse::<i64>().ok().map(|value| Int(value * sign, bits)),
                    Some((Lit::Bool(flag), _)) => Some(Bool(flag.value)),
                    _ => None,
                };
                if let Some(value) = value {
                    consts.insert(named.ident.to_string(), value);
                }
            }
            _ => {}
        }
    }
    let main = funcs
        .get("main")
        .copied()
        .ok_or("I need a synchronous fn main() to start.")?;
    if main.sig.asyncness.is_some() {
        return Err("This simulator does not schedule async or radio tasks. Try Blink, Button, Hello or a Rust lesson.".into());
    }
    let mut run = Machine {
        board,
        input,
        funcs,
        consts,
        scopes: vec![],
        calls: vec![],
        trace: Trace::default(),
        elapsed_us: 0,
        level: None,
        output: None,
        was_down: false,
        line: 1,
        budget: 10_000,
    };
    run.trace.end = match run.call(main, vec![]) {
        Ok(_) => "main returned.".into(),
        Err(why) if run.trace.frames.is_empty() => return Err(why),
        Err(why) if run.trace.frames.len() >= LIMIT => why,
        Err(why) => format!("Stopped at line {}: {why}", run.line),
    };
    Ok(run.trace)
}

const LIMIT: usize = 256;
struct Machine<'a> {
    board: &'a Board,
    input: &'a [(usize, bool)],
    funcs: BTreeMap<String, &'a ItemFn>,
    /// What the sketch names at its top for the whole of it, where the value is written out.
    consts: BTreeMap<String, Value>,
    scopes: Vec<BTreeMap<String, Value>>,
    calls: Vec<(String, usize)>,
    trace: Trace,
    elapsed_us: u64,
    level: Option<bool>,
    output: Option<String>,
    /// Whether the button was down when the kit was last asked for a press.
    was_down: bool,
    line: usize,
    budget: usize,
}

/// The line an expression begins on.
///
/// `span()` asks for every token of the expression to find the first, so to ask it of
/// each part of `1 + 1 + 1 + ...` is to walk the whole sum once for every `+` in it: a sum
/// of eight thousand took the simulator fifty seconds, in which the window stood still
/// (measured on 21 December 2026, on a sketch made for the purpose). An expression that
/// begins with another begins where that one does, so this goes down to the first part
/// and asks only that.
fn first_line(e: &Expr) -> usize {
    let mut first = e;
    loop {
        first = match first {
            Expr::Binary(b) if b.attrs.is_empty() => &b.left,
            Expr::Assign(a) if a.attrs.is_empty() => &a.left,
            Expr::Field(f) if f.attrs.is_empty() => &f.base,
            Expr::MethodCall(m) if m.attrs.is_empty() => &m.receiver,
            Expr::Call(c) if c.attrs.is_empty() => &c.func,
            Expr::Index(i) if i.attrs.is_empty() => &i.expr,
            Expr::Cast(c) if c.attrs.is_empty() => &c.expr,
            Expr::Try(t) if t.attrs.is_empty() => &t.expr,
            // These begin with a word or a sign of their own, which is asked alone: an
            // `else if` is an `if` inside an `if`, and a row of `!` is one inside the other.
            Expr::If(i) if i.attrs.is_empty() => return i.if_token.span.start().line,
            Expr::Unary(u) if u.attrs.is_empty() => return u.op.span().start().line,
            Expr::Paren(p) if p.attrs.is_empty() => return p.paren_token.span.open().start().line,
            Expr::Reference(r) if r.attrs.is_empty() => return r.and_token.spans[0].start().line,
            Expr::Return(r) if r.attrs.is_empty() => return r.return_token.span.start().line,
            _ => return first.span().start().line,
        };
    }
}

fn binding(p: &Pat) -> Sim<(String, u8)> {
    match p {
        Pat::Type(ty) => {
            let (name, _) = binding(&ty.pat)?;
            let bits = match ty.ty.as_ref() {
                syn::Type::Path(t) if t.path.is_ident("u8") => 8,
                syn::Type::Path(t) if t.path.is_ident("u16") => 16,
                syn::Type::Path(t) if t.path.is_ident("u32") => 32,
                _ => 0,
            };
            Ok((name, bits))
        }
        Pat::Ident(i) => Ok((i.ident.to_string(), 0)),
        Pat::Wild(_) => Ok(("_".into(), 0)),
        _ => Err("Only simple names are supported for now.".into()),
    }
}
fn path(e: &Expr) -> Sim<String> {
    if let Expr::Path(p) = e {
        return Ok(p
            .path
            .segments
            .iter()
            .map(|s| s.ident.to_string())
            .collect::<Vec<_>>()
            .join("::"));
    }
    Err("Expected a name.".into())
}
fn fit(v: Value, bits: u8) -> Sim<Value> {
    if bits == 0 {
        return Ok(v);
    }
    let n = v.number()?;
    if !(0..(1_i64 << bits)).contains(&n) {
        return Err(format!("{n} does not fit in a u{bits}."));
    }
    Ok(Int(n, bits))
}
fn arg(args: &[Value]) -> Sim<&Value> {
    args.first().ok_or_else(|| "An argument is missing.".into())
}

/// A test in the words the sketch has it in, for a sentence about it: `wait > 100`. A
/// test too long to read in one line is called "The test".
fn said(test: &Expr) -> String {
    let words = test
        .span()
        .source_text()
        .map(|text| text.split_whitespace().collect::<Vec<_>>().join(" "))
        .unwrap_or_default();
    if words.is_empty() || words.chars().count() > 44 {
        "The test".to_string()
    } else {
        words
    }
}

/// What is said of a word the simulator has no model of.
fn not_known(what: &str) -> String {
    format!(
        "The simulator does not know {what}. It knows the light, the button, waiting and \
         printing. Verify checks the whole sketch."
    )
}

impl<'a> Machine<'a> {
    fn wait(&mut self, line: usize, n: u64, unit: &str) -> Sim<Value> {
        let scale = if unit == "ms" { 1000 } else { 1 };
        let us = n.checked_mul(scale).ok_or("Clock overflow.")?;
        self.elapsed_us = self.elapsed_us.checked_add(us).ok_or("Clock overflow.")?;
        self.mark(line, format!("Wait {n} {unit}"))?;
        Ok(Unit)
    }

    fn pressed(&self) -> bool {
        let now = self.trace.frames.len();
        self.input
            .iter()
            .rev()
            .find(|(n, _)| *n <= now)
            .is_some_and(|(_, held)| *held)
    }
    fn height(&self) -> usize {
        self.calls.last().map_or(0, |c| c.1)
    }
    fn mark(&mut self, line: usize, effect: String) -> Sim<()> {
        if self.trace.frames.len() >= LIMIT {
            return Err(format!(
                "That is {LIMIT} operations, as far as the simulator goes. Restart it to watch again."
            ));
        }
        let mut locals = BTreeMap::new();
        for scope in &self.scopes[self.height()..] {
            for (name, v) in scope {
                if !name.starts_with('_') && !matches!(v, Devices | Delay | KitBoard | Unit) {
                    let value = match v {
                        Output(pin) => format!(
                            "{pin} {}",
                            if self.level == Some(true) {
                                "HIGH"
                            } else {
                                "LOW"
                            }
                        ),
                        Input(pin) => {
                            format!("{pin} {}", if self.pressed() { "LOW" } else { "HIGH" })
                        }
                        _ => v.label(),
                    };
                    locals.insert(name.clone(), value);
                }
            }
        }
        let led = self
            .board
            .led
            .filter(|l| Some(l.pin) == self.output.as_deref())
            .and_then(|l| self.level.map(|v| v != l.lit_when_low));
        let stack = self
            .calls
            .iter()
            .map(|c| c.0.as_str())
            .collect::<Vec<_>>()
            .join(" > ");
        self.trace.frames.push(Frame {
            line,
            effect,
            locals: locals.into_iter().collect(),
            stack,
            ms: self.elapsed_us / 1000,
            led,
        });
        Ok(())
    }
    fn lookup(&self, name: &str) -> Sim<Value> {
        self.scopes[self.height()..]
            .iter()
            .rev()
            .find_map(|s| s.get(name).cloned())
            .or_else(|| self.consts.get(name).cloned())
            .ok_or_else(|| format!("Cannot simulate {name}."))
    }
    fn assign(&mut self, name: String, value: Value, line: usize) -> Sim<Value> {
        let start = self.height();
        let slot = self.scopes[start..]
            .iter_mut()
            .rev()
            .find_map(|s| s.get_mut(&name))
            .ok_or("Unknown binding.")?;
        let bits = if let Int(_, b) = slot { *b } else { 0 };
        *slot = fit(value, bits)?;
        let message = format!("{name} = {}", slot.label());
        self.mark(line, message)?;
        Ok(Unit)
    }
    fn call(&mut self, f: &'a ItemFn, args: Vec<Value>) -> Sim<Value> {
        if self.calls.len() >= 10 {
            return Err("Call depth limit reached.".into());
        }
        if f.sig.inputs.len() != args.len() {
            return Err("The argument count is wrong. Try Verify.".into());
        }
        let name = f.sig.ident.to_string();
        self.calls.push((name.clone(), self.scopes.len()));
        let mut params = BTreeMap::new();
        for (param, arg) in f.sig.inputs.iter().zip(args) {
            let FnArg::Typed(pat) = param else {
                return Err("Cannot step into methods yet.".into());
            };
            let (key, bits) = binding(&pat.pat)?;
            params.insert(key, fit(arg, bits)?);
        }
        self.scopes.push(params);
        self.mark(f.sig.ident.span().start().line, format!("{name} begins"))?;
        let answer = self.block(&f.block)?;
        self.mark(
            f.block.brace_token.span.close().start().line,
            match &answer {
                Unit => format!("{name} ends"),
                value => format!("{name} gives back {}", value.label()),
            },
        )?;
        self.scopes.pop();
        self.calls.pop();
        Ok(answer)
    }
    fn block(&mut self, b: &Block) -> Sim<Value> {
        self.scopes.push(BTreeMap::new());
        let mut answer = Unit;
        for stmt in &b.stmts {
            let line = stmt.span().start().line;
            self.line = line;
            match stmt {
                Stmt::Local(l) => {
                    let (name, bits) = binding(&l.pat)?;
                    let init = l
                        .init
                        .as_ref()
                        .ok_or("Initialize each name when you declare it.")?;
                    let v = fit(self.eval(&init.expr)?, bits)?;
                    let text = format!("{name} = {}", v.label());
                    // The board has just said that it started: its name adds nothing.
                    let said_already = matches!(v, KitBoard);
                    self.scopes.last_mut().unwrap().insert(name, v);
                    if !said_already {
                        self.mark(line, text)?;
                    }
                }
                Stmt::Expr(e, semi) => {
                    let before = self.trace.frames.len();
                    answer = self.eval(e)?;
                    if before == self.trace.frames.len() {
                        self.mark(line, format!("Value: {}", answer.label()))?;
                    }
                    if semi.is_some() {
                        answer = Unit;
                    }
                }
                Stmt::Macro(m)
                    if m.mac
                        .path
                        .segments
                        .last()
                        .is_some_and(|s| s.ident == "println") =>
                {
                    use syn::{punctuated::Punctuated, Token};
                    let args = m
                        .mac
                        .parse_body_with(Punctuated::<Expr, Token![,]>::parse_terminated)
                        .map_err(|e| e.to_string())?;
                    let Some(Expr::Lit(fmt)) = args.first() else {
                        return Err("Expected a literal format string.".into());
                    };
                    let Lit::Str(text) = &fmt.lit else {
                        return Err("Expected a string.".into());
                    };
                    let mut message = text.value();
                    for arg in args.iter().skip(1) {
                        message = message.replacen("{}", &self.eval(arg)?.label(), 1);
                    }
                    if message.contains(['{', '}']) {
                        return Err("Only {} formatting is supported.".into());
                    }
                    self.mark(line, format!("Print: {message}"))?;
                }
                _ => return Err("This statement is outside the learning simulator.".into()),
            }
        }
        self.scopes.pop();
        Ok(answer)
    }
    fn eval(&mut self, e: &Expr) -> Sim<Value> {
        self.budget = self
            .budget
            .checked_sub(1)
            .ok_or("Evaluation budget reached.")?;
        let line = first_line(e);
        self.line = line;
        match e {
            Expr::Lit(lit) => match &lit.lit {
                Lit::Int(n) => {
                    let bits = match n.suffix() {
                        "u8" => 8,
                        "u16" => 16,
                        "u32" => 32,
                        _ => 0,
                    };
                    fit(
                        Int(n.base10_parse().map_err(|_| "Integer too large.")?, bits),
                        bits,
                    )
                }
                Lit::Bool(b) => Ok(Bool(b.value)),
                _ => Err("Only integers and bools can be watched.".into()),
            },
            Expr::Path(_) => match path(e)?.as_str() {
                "Level::High" => Ok(Bool(true)),
                "Level::Low" => Ok(Bool(false)),
                // What the kit knows of the board it was built for.
                "liyab::BOARD" | "BOARD" => Ok(Text(self.board.name.to_string())),
                name => self.lookup(name),
            },
            Expr::Paren(p) => self.eval(&p.expr),
            Expr::Reference(r) => self.eval(&r.expr),
            // The light and the button of the kit's board: `board.led`, `board.button`.
            Expr::Field(f) => {
                let syn::Member::Named(member) = &f.member else {
                    return Err("Only a field with a name is simulated.".into());
                };
                match (self.eval(&f.base)?, member.to_string().as_str()) {
                    (KitBoard, "led") => Ok(KitLight),
                    (KitBoard, "button") => Ok(KitButton),
                    _ => Err(not_known(&format!(".{member}"))),
                }
            }
            Expr::Unary(u) if matches!(u.op, syn::UnOp::Not(_)) => {
                Ok(Bool(!self.eval(&u.expr)?.flag()?))
            }
            Expr::Loop(lp) => {
                let mut begun = false;
                loop {
                    let words = if begun {
                        "Back to the top of the loop"
                    } else {
                        "The loop begins"
                    };
                    self.mark(line, words.into())?;
                    begun = true;
                    self.block(&lp.body)?;
                }
            }
            Expr::While(w) => {
                loop {
                    let test = self.eval(&w.cond)?.flag()?;
                    let asked = said(&w.cond);
                    self.mark(
                        line,
                        if test {
                            format!("{asked} is true: once round the loop")
                        } else {
                            format!("{asked} is false: the loop ends")
                        },
                    )?;
                    if !test {
                        break;
                    }
                    self.block(&w.body)?;
                }
                Ok(Unit)
            }
            Expr::ForLoop(fl) => {
                let Expr::Range(range) = fl.expr.as_ref() else {
                    return Err("Use a bounded integer range such as 0..3.".into());
                };
                let (Some(a), Some(b)) = (&range.start, &range.end) else {
                    return Err("The range needs both endpoints.".into());
                };
                let start = self.eval(a)?.number()?;
                let end = self.eval(b)?.number()?;
                let (name, _) = binding(&fl.pat)?;
                let stop = if matches!(range.limits, syn::RangeLimits::Closed(_)) {
                    end.checked_add(1).ok_or("Range too large.")?
                } else {
                    end
                };
                for i in start..stop {
                    self.scopes
                        .push(BTreeMap::from([(name.clone(), Int(i, 0))]));
                    self.mark(
                        line,
                        format!("Round {} of the loop: {name} = {i}", i - start + 1),
                    )?;
                    self.block(&fl.body)?;
                    self.scopes.pop();
                }
                Ok(Unit)
            }
            Expr::If(branch) => {
                let test = self.eval(&branch.cond)?.flag()?;
                let asked = said(&branch.cond);
                self.mark(
                    line,
                    if test {
                        format!("{asked} is true: the block runs")
                    } else if branch.else_branch.is_some() {
                        format!("{asked} is false: the else block runs")
                    } else {
                        format!("{asked} is false: the block is skipped")
                    },
                )?;
                if test {
                    self.block(&branch.then_branch)
                } else if let Some((_, otherwise)) = &branch.else_branch {
                    self.eval(otherwise)
                } else {
                    Ok(Unit)
                }
            }
            Expr::Block(b) => self.block(&b.block),
            Expr::Assign(a) => {
                let value = self.eval(&a.right)?;
                self.assign(path(&a.left)?, value, line)
            }
            Expr::Binary(b) => {
                let v = self.eval(&b.left)?;
                if matches!(b.op, BinOp::And(_)) {
                    return Ok(Bool(v.flag()? && self.eval(&b.right)?.flag()?));
                }
                if matches!(b.op, BinOp::Or(_)) {
                    return Ok(Bool(v.flag()? || self.eval(&b.right)?.flag()?));
                }
                let w = self.eval(&b.right)?;
                if let (Bool(left), Bool(right)) = (&v, &w) {
                    return match b.op {
                        BinOp::Eq(_) => Ok(Bool(left == right)),
                        BinOp::Ne(_) => Ok(Bool(left != right)),
                        _ => Err("Expected a boolean comparison.".into()),
                    };
                }
                let (x, y) = (v.number()?, w.number()?);
                let n = match b.op {
                    BinOp::Eq(_) => return Ok(Bool(x == y)),
                    BinOp::Ne(_) => return Ok(Bool(x != y)),
                    BinOp::Gt(_) => return Ok(Bool(x > y)),
                    BinOp::Lt(_) => return Ok(Bool(x < y)),
                    BinOp::Ge(_) => return Ok(Bool(x >= y)),
                    BinOp::Le(_) => return Ok(Bool(x <= y)),
                    BinOp::Add(_) | BinOp::AddAssign(_) => x.checked_add(y),
                    BinOp::Sub(_) | BinOp::SubAssign(_) => x.checked_sub(y),
                    BinOp::Mul(_) => x.checked_mul(y),
                    BinOp::Div(_) => x.checked_div(y),
                    BinOp::Rem(_) => x.checked_rem(y),
                    _ => return Err("This operator is not simulated.".into()),
                }
                .ok_or("Overflow or division by zero.")?;
                let bits = if let Int(_, bits) = v { bits } else { 0 };
                let result = fit(Int(n, bits), bits)?;
                if matches!(b.op, BinOp::AddAssign(_) | BinOp::SubAssign(_)) {
                    self.assign(path(&b.left)?, result, line)
                } else {
                    Ok(result)
                }
            }
            Expr::Call(c) => {
                let name = path(&c.func)?;
                match name.as_str() {
                    "esp_hal::init" => Ok(Devices),
                    "Delay::new" => Ok(Delay),
                    // The words of the Liyab kit that a first sketch uses.
                    "Board::start" => {
                        let led = self.board.led.ok_or("This board has no light to simulate.")?;
                        self.output = Some(led.pin.to_string());
                        self.level = Some(led.lit_when_low);
                        self.mark(line, "The board starts, with its light off".into())?;
                        Ok(KitBoard)
                    }
                    "wait_ms" | "wait_us" => {
                        let n = self.eval(c.args.first().ok_or("Missing time.")?)?.number()?;
                        let n = u64::try_from(n).map_err(|_| "Negative time.")?;
                        self.wait(line, n, if name == "wait_ms" { "ms" } else { "us" })
                    }
                    // Only the display rounds down to milliseconds. Two short waits add up.
                    "milsec" | "millis" => Ok(Int((self.elapsed_us / 1000) as i64, 0)),
                    "microsec" | "micsec" | "micros" => {
                        Ok(Int(i64::try_from(self.elapsed_us).map_err(|_| "Clock overflow.")?, 0))
                    }
                    "dec" | "hex" | "bin" | "oct" if !self.funcs.contains_key(&name) => {
                        if c.args.len() != 1 {
                            return Err(format!("{name} needs one number."));
                        }
                        let n = self.eval(&c.args[0])?.number()?;
                        if n < 0 && name != "dec" {
                            // The simulator does not track the width of signed integers.
                            return Err("Use a nonnegative number for this base in Debug.".into());
                        }
                        Ok(Text(match name.as_str() {
                            "hex" => format!("{n:X}"),
                            "bin" => format!("{n:b}"),
                            "oct" => format!("{n:o}"),
                            _ => n.to_string(),
                        }))
                    }
                    "Output::new" | "Input::new" => {
                        let Some(Expr::Field(f)) = c.args.first() else {
                            return Err("Use a GPIO field from peripherals.".into());
                        };
                        let syn::Member::Named(pin) = &f.member else {
                            return Err("Expected a GPIO name.".into());
                        };
                        let pin = pin.to_string();
                        if name == "Input::new" {
                            if self.board.button != Some(pin.as_str()) {
                                return Err("Only the BOOT input is simulated.".into());
                            }
                            Ok(Input(pin))
                        } else {
                            if self.output.is_some() {
                                return Err("Only one output pin is simulated.".into());
                            }
                            self.output = Some(pin.clone());
                            self.level = Some(
                                self.eval(c.args.get(1).ok_or("Missing initial level.")?)?
                                    .flag()?,
                            );
                            Ok(Output(pin))
                        }
                    }
                    "u32::from" => fit(self.eval(c.args.first().ok_or("Missing value.")?)?, 32),
                    _ => {
                        let f = *self
                            .funcs
                            .get(&name)
                            .ok_or_else(|| not_known(&format!("{name}()")))?;
                        let args = c
                            .args
                            .iter()
                            .map(|a| self.eval(a))
                            .collect::<Sim<Vec<_>>>()?;
                        self.mark(line, format!("Call {name}()"))?;
                        self.call(f, args)
                    }
                }
            }
            Expr::MethodCall(m) => {
                let object = self.eval(&m.receiver)?;
                let args = m
                    .args
                    .iter()
                    .map(|a| self.eval(a))
                    .collect::<Sim<Vec<_>>>()?;
                let method = m.method.to_string();
                match (&object, method.as_str()) {
                    (KitLight, "toggle" | "on" | "off" | "set") => {
                        let led = self.board.led.ok_or("This board has no light to simulate.")?;
                        let was_lit = self.level.is_some_and(|level| level != led.lit_when_low);
                        let lit = match method.as_str() {
                            "toggle" => !was_lit,
                            "on" => true,
                            "off" => false,
                            _ => arg(&args)?.flag()?,
                        };
                        self.level = Some(lit != led.lit_when_low);
                        self.mark(line, format!("The light goes {}", if lit { "on" } else { "off" }))?;
                        Ok(Unit)
                    }
                    (KitLight, "color" | "colour") => {
                        let led = self.board.led.ok_or("This board has no light to simulate.")?;
                        let mut shares = [0_i64; 3];
                        for (share, value) in shares.iter_mut().zip(&args) {
                            *share = value.number()?;
                        }
                        let [red, green, blue] = shares;
                        let lit = red + green + blue > 0;
                        self.level = Some(lit != led.lit_when_low);
                        self.mark(
                            line,
                            if lit {
                                format!("The light shows red {red}, green {green}, blue {blue}")
                            } else {
                                "The light goes off".to_string()
                            },
                        )?;
                        Ok(Unit)
                    }
                    (KitLight, "has_color" | "has_colour") => Ok(Bool(self.board.led.is_some_and(|led| led.pixel))),
                    (KitLight, "is_on") => {
                        let led = self.board.led.ok_or("This board has no light to simulate.")?;
                        Ok(Bool(self.level.is_some_and(|level| level != led.lit_when_low)))
                    }
                    (KitButton, "is_pressed") => Ok(Bool(self.pressed())),
                    (KitButton, "was_pressed") => {
                        // True once for each press: on the way down, and not while held.
                        let down = self.pressed();
                        let pressed = down && !self.was_down;
                        self.was_down = down;
                        Ok(Bool(pressed))
                    }
                    (Input(_), "is_low") => Ok(Bool(self.pressed())),
                    (Input(_), "is_high") => Ok(Bool(!self.pressed())),
                    (Output(pin), "set_level" | "toggle" | "set_high" | "set_low") => {
                        let level = match method.as_str() {
                            "toggle" => !self.level.ok_or("Unknown output level.")?,
                            "set_high" => true,
                            "set_low" => false,
                            _ => arg(&args)?.flag()?,
                        };
                        self.level = Some(level);
                        self.mark(
                            line,
                            format!("{pin} goes {}", if level { "HIGH" } else { "LOW" }),
                        )?;
                        Ok(Unit)
                    }
                    (Delay, "delay_millis") => {
                        let n =
                            u64::try_from(arg(&args)?.number()?).map_err(|_| "Negative time.")?;
                        self.wait(line, n, "ms")
                    }
                    (Int(n, bits), "wrapping_add") if *bits > 0 => {
                        let amount = arg(&args)?.number()?;
                        Ok(Int(n.wrapping_add(amount).rem_euclid(1_i64 << bits), *bits))
                    }
                    _ => Err(not_known(&format!(".{method}()"))),
                }
            }
            _ => Err(
                "This expression is not supported. Verify for the real compiler's result.".into(),
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{boards, examples, lessons};
    fn c3() -> &'static Board {
        boards::find("esp32-c3-supermini").unwrap()
    }
    fn run(name: &str, input: &[(usize, bool)]) -> Trace {
        let board = c3();
        let program = examples::find(board.family, name).unwrap().for_board(board);
        trace(&program, board, input).unwrap()
    }
    #[test]
    fn actual_blink_loops_back_and_an_active_low_led_lights() {
        // The boards whose first blink is written against the library of the chip.
        let with_a_plain_blink = boards::all()
            .iter()
            .filter(|b| b.can_build() && examples::find(b.family, "blink").is_some());
        for board in with_a_plain_blink {
            let src = examples::find(board.family, "blink")
                .unwrap()
                .for_board(board);
            let t = trace(&src, board, &[]).unwrap();
            assert_eq!(t.frames.len(), LIMIT, "{} {}", board.name, t.end);
            let toggles: Vec<_> = t
                .frames
                .iter()
                .filter(|f| f.effect.contains("goes"))
                .collect();
            assert_eq!(toggles[0].line, toggles[1].line);
            assert_eq!(toggles[0].led, Some(true));
            assert_eq!(toggles[1].led, Some(false));
            assert_eq!(toggles[1].ms, 500);
        }
    }
    #[test]
    fn the_blink_of_the_kit_runs_on_every_board_that_has_it() {
        for id in ["esp32-c3-supermini", "esp32-devkit-v1", "rp2040-zero", "pico"] {
            let board = boards::find(id).unwrap();
            let source = examples::find(board.family, "kit-blink").unwrap().for_board(board);
            let t = trace(&source, board, &[]).unwrap();
            assert_eq!(t.frames.len(), LIMIT, "{id}: {}", t.end);
            assert!(
                t.frames.iter().take(3).any(|f| f.effect.contains("The board starts")),
                "{id}: {:?}",
                t.frames.iter().take(3).map(|f| f.effect.as_str()).collect::<Vec<_>>()
            );
            let toggles: Vec<_> = t.frames.iter().filter(|f| f.effect.contains("goes")).collect();
            // On, then off half a second later, whichever way round the pin of the board is.
            assert_eq!(toggles[0].effect, "The light goes on", "{id}");
            assert_eq!(toggles[0].led, Some(true), "{id}");
            assert_eq!(toggles[1].led, Some(false), "{id}");
            assert_eq!(toggles[1].ms, 500, "{id}");
        }
    }
    #[test]
    fn the_button_of_the_kit_is_counted_once_for_each_press() {
        let board = boards::find("rp2040-zero").unwrap();
        let source = examples::find(board.family, "kit-button").unwrap().for_board(board);
        // Held from the twentieth step to the sixtieth, and again from the hundredth.
        let t = trace(&source, board, &[(20, true), (60, false), (100, true)]).unwrap();
        assert_eq!(t.frames.len(), LIMIT, "{}", t.end);
        let said: Vec<&str> = t
            .frames
            .iter()
            .filter(|f| f.effect.starts_with("Print:"))
            .map(|f| f.effect.as_str())
            .collect();
        assert_eq!(said, ["Print: pressed 1 times", "Print: pressed 2 times"]);
        // The light follows the button: on while it is held, off before and between.
        assert!(t.frames.iter().take(15).all(|f| f.led != Some(true)));
        assert!(t.frames.iter().skip(30).take(25).any(|f| f.led == Some(true)));
        assert!(t.frames.iter().skip(75).take(20).all(|f| f.led == Some(false)));
    }
    #[test]
    fn a_switch_can_change_the_route_during_the_run() {
        let t = run("button", &[(11, true), (20, false)]);
        assert_eq!(t.frames.len(), LIMIT, "{}", t.end);
        assert!(t.frames.iter().take(11).any(|f| f.effect.contains("else")));
        assert!(t
            .frames
            .iter()
            .skip(11)
            .take(9)
            .any(|f| f.led == Some(true)));
        // Releasing BOOT changes the next input read, not the output latch.
        assert!(
            t.frames[22].effect.ends_with("is false: the else block runs"),
            "{}",
            t.frames[22].effect
        );
        assert_eq!(t.frames[22].led, Some(true));
        assert!(t.frames.iter().skip(23).all(|f| f.led == Some(false)));
    }
    #[test]
    fn a_counter_reaches_the_printed_sentence() {
        assert!(run("hello", &[])
            .frames
            .iter()
            .any(|f| f.effect.contains("said this 3 times")));
    }
    #[test]
    fn descending_into_a_function_moves_the_pc_and_binds_an_argument() {
        let t = trace(
            "fn double(x:u32)->u32{\n 2*x\n}\nfn main(){\nlet k=double(6);\n}",
            c3(),
            &[],
        )
        .unwrap();
        assert!(t
            .frames
            .iter()
            .any(|f| f.stack == "main > double" && f.line == 2));
        assert!(t.frames.iter().any(|f| f.line == 5 && f.effect == "k = 12"));
    }
    #[test]
    fn a_number_named_at_the_top_of_a_sketch_is_known_all_through_it() {
        let source = "const PAUSE: u32 = 250;\nconst LOW: i32 = -5;\nconst WORKED_OUT: u32 = PAUSE * 2;\nfn main() {\n    let a = PAUSE + 1;\n    let b = LOW;\n    let c = WORKED_OUT;\n}\n";
        let trace = trace(source, c3(), &[]).unwrap();
        let named = |frame: &Frame, name: &str| {
            frame
                .locals
                .iter()
                .find(|(key, _)| key == name)
                .map(|(_, value)| value.clone())
        };
        let last = trace.frames.last().unwrap();
        assert_eq!(named(last, "a").as_deref(), Some("251"));
        assert_eq!(named(last, "b").as_deref(), Some("-5"));
        // The names themselves are not among what changes: they are the same all through.
        assert!(named(last, "PAUSE").is_none());
        // One that is worked out from another is not known, and the run says where it stopped.
        assert_eq!(trace.end, "Stopped at line 7: Cannot simulate WORKED_OUT.");
    }

    #[test]
    fn a_function_is_stepped_over_as_one_step_and_stepped_out_of_to_its_caller() {
        let source = "fn double(x: u32) -> u32 {\n    let twice = x * 2;\n    twice\n}\nfn main() {\n    let a = 3;\n    let b = double(a);\n    let c = b + 1;\n}\n";
        let trace = trace(source, c3(), &[]).unwrap();
        let depths: Vec<usize> = trace.frames.iter().map(Frame::depth).collect();
        assert!(depths.contains(&1) && depths.contains(&2), "{depths:?}");
        let call = trace.frames.iter().position(|frame| frame.depth() == 2).unwrap() - 1;
        assert_eq!(trace.frames[call].depth(), 1);
        // One step on goes into the function. A step over runs it through and ends back
        // in main, on a later operation, with what it gave.
        assert_eq!(trace.frames[call + 1].stack, "main > double");
        let over = trace.over(call);
        assert!(over > call + 1 && trace.frames[over].depth() == 1, "{over} from {call}");
        assert!(trace.frames[call + 1..over].iter().all(|frame| frame.depth() == 2));
        // From inside it, a step out ends on the same operation, and a step over there
        // only takes one step: nothing is called from inside.
        assert_eq!(trace.out(call + 1), over);
        assert_eq!(trace.over(call + 1), call + 2);
        // In main a step out runs to the end, and nothing goes past the last operation.
        let last = trace.frames.len() - 1;
        assert_eq!(trace.out(call), last);
        assert_eq!(trace.over(last), last);
        assert_eq!(trace.out(last), last);
        assert_eq!(trace.over(last + 10), last);
    }

    #[test]
    fn supported_rust_lessons_run_the_actual_expressions() {
        for id in [
            "names-for-values",
            "numbers-have-sizes",
            "functions",
            "who-owns-the-pin",
            "lending-the-light",
        ] {
            let l = lessons::find(id).unwrap();
            let source = l.code_for(l.program_at(1).unwrap(), c3()).unwrap();
            let t = trace(&source, c3(), &[]).unwrap();
            assert_eq!(t.frames.len(), LIMIT, "{id}: {}", t.end);
            if id == "numbers-have-sizes" {
                assert!(t.frames.iter().any(|f| f.effect == "small = 0"));
            }
        }
    }
    #[test]
    fn the_two_lessons_on_stepping_show_what_they_say() {
        let board = boards::find("rp2040-zero").unwrap();
        // "Step through": the wait is given, used, and made shorter down to a hundred.
        let lesson = lessons::find("step-through").unwrap();
        let source = lesson.code_for("faster", board).unwrap();
        let t = trace(&source, board, &[]).unwrap();
        let said: Vec<&str> = t.frames.iter().map(|f| f.effect.as_str()).collect();
        assert_eq!(said[0], "main begins");
        assert_eq!(said[1], "The board starts, with its light off");
        assert_eq!(said[2], "wait = 400");
        assert_eq!(said[3], "The loop begins");
        assert_eq!(said[5], "Wait 400 ms");
        assert_eq!((t.frames[5].ms, t.frames[5].led), (400, Some(true)));
        assert_eq!(said[6], "wait > 100 is true: the block runs");
        assert_eq!(said[7], "wait = 300");
        assert_eq!(said[8], "Back to the top of the loop");
        assert!(said.contains(&"wait = 100") && !said.contains(&"wait = 0"));
        assert!(said.contains(&"wait > 100 is false: the block is skipped"));

        // "Finding a mistake": three blinks, and the count that never moves.
        let lesson = lessons::find("finding-a-mistake").unwrap();
        let source = lesson.code_for("three", board).unwrap().replace("\r\n", "\n");
        let t = trace(&source, board, &[]).unwrap();
        let skipped = "blinks == 3 is false: the block is skipped";
        assert_eq!(t.frames[8].effect, skipped);
        assert_eq!(t.frames[20].effect, skipped);
        assert!(t.frames[20].locals.contains(&("blinks".to_string(), "0".to_string())));
        assert!(t.frames.iter().all(|f| f.effect != "Wait 1000 ms"));
        // Mended as the lesson asks: the count climbs, and the pause comes.
        let second_wait = "board.led.off();\n        wait_ms(100);\n";
        assert!(source.contains(second_wait), "{source}");
        let mended = source.replacen(
            second_wait,
            "board.led.off();\n        wait_ms(100);\n        blinks += 1;\n",
            1,
        );
        let t = trace(&mended, board, &[]).unwrap();
        assert!(t.frames.iter().any(|f| f.effect == "blinks = 3"));
        assert!(t.frames.iter().any(|f| f.effect == "Wait 1000 ms"));
    }

    #[test]
    fn small_waits_and_the_four_bases_are_visible_in_debug() {
        let source = r#"use liyab::prelude::*;
#[entry]
fn main() -> ! {
    let _board = Board::start();
    wait_us(750);
    println!("{} {}", milsec(), microsec());
    wait_us(375);
    println!("{} {} {} {}", milsec(), microsec(), micsec(), micros());
    let n = 42_u8;
    println!("{} {} {} {}", dec(n), hex(n), bin(n), oct(n));
    loop {
        wait_ms(1000);
    }
}"#;
        let t = trace(source, c3(), &[]).unwrap();
        let output: Vec<_> = t.frames.iter()
            .filter_map(|f| Some((f.ms, f.effect.strip_prefix("Print: ")?)))
            .collect();
        assert_eq!(output, [(0, "0 750"), (1, "1 1125 1125 1125"), (1, "42 2A 101010 52")]);
    }

    #[test]
    fn the_words_of_before_15_december_2026_are_stepped_as_the_new_ones() {
        // `millis`, `micros` and `colour` were the words until the owner asked for ones
        // that read more easily. A sketch written with them is stepped through alike.
        let board = boards::find("rp2040-zero").unwrap();
        let sketch = |clock: &str, micro: &str, color: &str| {
            format!(
                "use liyab::prelude::*;\n#[entry]\nfn main() -> ! {{\n    let mut board = Board::start();\n    wait_ms(250);\n    let now = {clock}();\n    let fine = {micro}();\n    board.led.{color}(0, 9, 0);\n    loop {{\n        wait_ms(10);\n    }}\n}}\n"
            )
        };
        let new = trace(&sketch("milsec", "microsec", "color"), board, &[]).unwrap();
        let previous = trace(&sketch("milsec", "micsec", "color"), board, &[]).unwrap();
        let old = trace(&sketch("millis", "micros", "colour"), board, &[]).unwrap();
        let said = |t: &Trace| t.frames.iter().take(8).map(|f| f.effect.clone()).collect::<Vec<_>>();
        assert_eq!(said(&new), said(&old));
        assert_eq!(said(&new), said(&previous));
        assert!(said(&new).contains(&"now = 250".to_string()), "{:?}", said(&new));
        assert!(said(&new).contains(&"fine = 250000".to_string()), "{:?}", said(&new));
        assert!(said(&new).contains(&"The light shows red 0, green 9, blue 0".to_string()), "{:?}", said(&new));
    }

    #[test]
    fn the_colored_light_of_a_board_is_named_as_it_is_set() {
        let board = boards::find("rp2040-zero").unwrap();
        let source = examples::find(board.family, "kit-first-light").unwrap().for_board(board);
        let t = trace(&source, board, &[]).unwrap();
        assert_eq!(t.frames.len(), LIMIT, "{}", t.end);
        let said: Vec<&str> = t.frames.iter().take(16).map(|f| f.effect.as_str()).collect();
        assert!(said.contains(&"The light shows red 40, green 0, blue 0"), "{said:?}");
        assert!(said.contains(&"The light shows red 0, green 40, blue 0"), "{said:?}");
        let first = format!("Print: round 1 on the {}: red", board.name);
        assert!(said.contains(&first.as_str()), "{said:?}");
        // Dark is the light going off, and the clock has gone four and a half seconds.
        let dark = t.frames.iter().find(|f| f.effect == "The light goes off").unwrap();
        assert_eq!((dark.ms, dark.led), (4500, Some(false)));
    }

    #[test]
    fn a_sketch_nested_deeper_than_is_followed_is_refused_in_words() {
        let sketch = |inside: &str| {
            format!("#![no_std]\n#![no_main]\nuse liyab::prelude::*;\n#[entry]\nfn main() -> ! {{\n    let mut board = Board::start();\n    {inside}\n    loop {{}}\n}}\n")
        };
        let nested = |times: usize| format!("{}board.led.toggle();{}", "if true {".repeat(times), "}".repeat(times));
        // Before 21 December 2026 this ended Liyab: the reader ran out of stack.
        assert_eq!(
            trace(&sketch(&nested(400)), c3(), &[]).unwrap_err(),
            "This sketch is nested deeper than the simulator follows."
        );
        // As deep as is followed, it is read and run, on a stack of its own.
        let followed = trace(&sketch(&nested(200)), c3(), &[]).expect("two hundred deep is followed");
        assert!(!followed.frames.is_empty());
        // What is long and not deep is the same to the reader: each `+` is a level, and
        // so is each `!`. They are run as far as the simulator goes, and nothing ends.
        for long in [
            format!("let _sum = 1{};", " + 1".repeat(7_000)),
            format!("let _not = {}true;", "!".repeat(1_000)),
            format!("let _chain = board{};", ".led".repeat(7_000)),
            format!("let mut a = 0; a{} = 1;", " = a".repeat(7_000)),
            format!("if false {{}}{} else {{}}", " else if false {}".repeat(1_500)),
        ] {
            let _ = trace(&sketch(&long), c3(), &[]);
        }
    }

    #[test]
    fn the_line_of_an_expression_is_the_line_of_its_first_part() {
        // What `first_line` gives is what `span()` gives, for the shapes it goes down and
        // for those it asks whole, over two lines and with a mark before the expression.
        for written in [
            "1 + 2",
            "\n\n  a\n + b\n + c",
            "\nboard\n  .led\n  .toggle()",
            "\n\nf(1)\n  (2)",
            "a[0]\n[1]",
            "\n1 as u8\n as u16",
            "\na = \nb",
            "\n\n!\ntrue",
            "\n(\n1 + 2)",
            "\n#[allow(unused)]\n1 + 2",
            "\nif true {\n 1 } else {\n 2 }",
            "\n\n\nx?",
            "\n\n  if a { 1 }\n else if b { 2 }\n else { 3 }",
            "\n!\n!\ntrue",
            "\n-\n1",
            "\n\n*\nx",
            "\n&\nx",
            "\n&mut\n x",
            "\n\nreturn\n 1",
            "\n(\n(\n1))",
            "\n\n{\n 1 }",
            "\n|| \n1",
            "\n\nloop {\n }",
            "\n'outer: loop {\n }",
            "\nwhile true {\n }",
            "\n[\n1, 2]",
            "\nmatch x {\n _ => 1 }",
        ] {
            let read: Expr = syn::parse_str(written).unwrap_or_else(|problem| panic!("{written:?}: {problem}"));
            assert_eq!(first_line(&read), read.span().start().line, "{written:?}");
        }
    }

    #[test]
    fn no_infinite_loops_or_invented_values() {
        assert_eq!(
            trace("fn main(){loop{}}", c3(), &[]).unwrap().frames.len(),
            LIMIT
        );
        assert!(trace("fn main(){let k=unknown();}", c3(), &[])
            .unwrap()
            .end
            .contains("unknown"));
        assert!(trace("async fn main(){}", c3(), &[]).is_err());
        assert!(trace("fn main(){let k=10/0;}", c3(), &[])
            .unwrap()
            .end
            .contains("zero"));
        assert!(trace("fn main(", c3(), &[]).is_err());
    }
}
