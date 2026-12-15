"""Run the worked Rust calculations from the checked-in workshops on the host.

Compile the literal bodies of only these lesson programs, not editor input. Do not
use this on untrusted repositories. Each expected answer is authored separately.
"""
import json
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[1]


def main():
    source = ROOT / 'crates' / 'liyab-core' / 'lessons' / 'workshops.json'
    lessons = json.loads(source.read_text(encoding='utf-8'))
    output = ROOT / 'scratch' / 'host-models'
    output.mkdir(exist_ok=True, parents=True)
    lines = ['fn main() {']
    expected = []
    seen = set()
    for item in lessons:
        if 'code' not in item:
            continue
        program = item['code']['model']['kit']
        start = '    loop {\n'
        end = '        wait_ms(1000);\n'
        if program.count(start) != 1 or program.count(end) != 1 or item['id'] in seen:
            raise ValueError(item['id'])
        seen.add(item['id'])
        body = program.split(start, 1)[1].split(end, 1)[0]
        lines.extend(['    {', '        println!("' + item['id'] + '");', body, '    }'])
        expected.extend([item['id'], item['expected_output']])
    if len(seen) < 62:
        raise ValueError('Missing worked programs')
    lines.append('}')
    path = output / 'models.rs'
    program = output / 'models.exe'
    path.write_text('\n'.join(lines), encoding='utf-8')
    subprocess.run(['rustc', '--edition=2024', '-Dwarnings', path, '-o', program],
                   cwd=ROOT, check=True, timeout=180)
    actual = subprocess.run([program], cwd=output, text=True, encoding='utf-8',
                            capture_output=True, check=True, timeout=15).stdout
    if actual != '\n'.join(expected) + '\n':
        import difflib
        raise ValueError('\n'.join(difflib.unified_diff('\n'.join(expected).splitlines(), actual.splitlines())))
    print(f'{len(seen)} host models passed. All output lines matched.')



def coach_checks():
    """The question is input only. Compile only bounded snippets from approved coach cases."""
    import os
    import hashlib
    import re
    import itertools

    out = ROOT / 'scratch' / 'host-models'
    checker = Path(os.environ.get('CARGO_TARGET_DIR', ROOT / 'target')) / 'release' / 'liyab-check.exe'
    env = os.environ.copy()
    for name in list(env):
        if name.upper().startswith('LIYAB_'):
            del env[name]
    env['CARGO_NET_OFFLINE'] = 'true'
    env['LIYAB_HOME'] = str(ROOT / 'scratch' / 'home')
    examples = []
    records = []

    def ask(question, board='rp2040-zero'):
        output = subprocess.run([checker, 'ask', question, '--board', board], cwd=ROOT,
                                env=env, capture_output=True, text=True, encoding='utf-8',
                                check=True, timeout=45).stdout
        lines = [line[5:] for line in output.splitlines() if line.startswith('  |  ')]
        code = '\n'.join(lines)
        if not code or not re.search(r'voice: ask/(?:coach-|how-every|millis-pattern|debounce|how-threshold|how-scale)', output):
            raise ValueError(f'Not a generated exercise: {question}: {output[:150]}')
        if any(word in code for word in ('unsafe', 'extern ', 'include!', 'include_str!', 'include_bytes!', 'std::')):
            raise ValueError('Only the closed lesson subset belongs in the harness')
        records.append({'question':question, 'board':board, 'body':code})
        examples.append(code)
        return code, output

    def require(condition, message):
        if not condition:
            raise ValueError(message)

    for times, (on, off) in itertools.product([1, 2, 4, 7, 12, 31], [(11, 37), (125, 375), (50, 50)]):
        body, _ = ask(f'Blink my light {times} times with {on}ms on and {off}ms off')
        require(f'0..{times} ' in body, 'wrong repeat count')
        require(re.findall(r'wait_ms\((\d+)\)', body) == [str(on), str(off)], 'wrong phase order')
    for hz, seconds in [(1, 8), (2, 3), (5, 7), (10, 2), (25, 1)]:
        body, _ = ask(f'Make the LED green at {hz} Hz for {seconds} seconds')
        require(f'0..{hz * seconds} ' in body, 'wrong number of frequency cycles')
        require(body.count(f'wait_ms({500 // hz})') == 2, 'wrong half period')
    for color, args in [('red', '16, 0, 0'), ('green', '0, 16, 0'), ('blue','0, 0, 16')]:
        body, _ = ask(f'Set my onboard NeoPixel to dim {color}')
        require(f'color({args})' in body, 'wrong RGB channels')
    for value in (15, 42, 127, 255):
        for base, style in [('hexadecimal', 'X'), ('binary', 'b'), ('octal', 'o')]:
            _, output = ask(f'Print {value} in {base}')
            require('Serial output: ' + format(value, style) in output, 'wrong base')
    ask('Why does 700 microamps show zero milliamps on my INA219?')
    ask('What is the difference between dec(42) and temperature.dec()?')
    ask('How do I blink an LED every 250 ms without blocking the button?', 'esp32-c3-supermini')
    station, _ = ask('Sample analog every 100 ms and toggle the LED every 650 ms while checking a button',
                     'esp32-c3-supermini')
    stream, _ = ask('How do I send a sensor reading every 250 ms over a WebSocket from my ESP32-C3?',
                    'esp32-c3-supermini')

    challenges = [
        'Read the potentiometer every 25ms, average the last 8 samples and print the result every 500ms.',
        'Turn the LED on above 2200 mV and off below 1800 mV. Sample the ADC every 40 ms.',
        'Average 4 analog samples every 20 ms. Switch the LED on above 2.4 V and off below 1.7 V. Report the average every 500 ms. Use the button to pause and resume.',
        'Count button presses, debounce for 35 ms and print the count every 100 ms.',
        'Blink 6 times without blocking, 80ms on and 220ms off. Keep reading the button.',
        'Read the knob at 20 Hz, smooth it using a 5 sample moving average and blink the LED every 900ms.',
        'Blink three times, 20 ms on, 100 ms off. Use no wait_ms.',
        'Set the RP2040-Zero onboard pixel to blue at 25% brightness.',
        'Print 0x2A in binary with 8 digits.',
        'I want 10-bit ADC readings converted to mV at a 3300 mV reference.',
        'Print 255 in hex with 4 digits padded with zeroes.',
        'How do I stop contact bounce on a pushbutton without using delay?',
        'Blink twice with 750 microseconds on and 2250 microseconds off.',
        'Average the last 4 readings of the knob. Sample every 10 ms and report every 20 ms.',
        'Read the analog pin every 10ms. LED on above 2200 mV and off below 1800 mV.',
        'Blink 3 times without blocking, 300us on and 1700us off.',
        'Sample every 8ms. Turn on below 1.2 V and off above 1.8 V.',
    ]
    bodies = []
    for index, query in enumerate(challenges):
        board = 'rp2040-zero' if index == 7 else 'esp32-c3-supermini'
        source, _ = ask(query, board)
        bodies.append(source)
    for a, b, count in itertools.product((50, 200), (750, 1000), (2, 5, 16)):
        query = f'Toggle LED every {b}ms and sample the ADC every {a}ms. Average the last {count} readings.'
        body, _ = ask(query, 'esp32-c3-supermini')
        require(f'light = Every::ms({b})' in body and f'sample = Every::ms({a})' in body, query)
        require(f'[0_u32; {count}]' in body, query)
    require('color(0, 0, 64)' in bodies[7], 'wrong percentage')
    require('42_u32' in bodies[8] and ':08b' in bodies[8], 'base and width mixed')
    require('255_u32' in bodies[10] and ':04X' in bodies[10], 'wrong padded hex')
    require('wait_us(750)' in bodies[12] and 'wait_us(2250)' in bodies[12], 'us scale')
    require('Every::ms(50)' in bodies[5] and 'Every::ms(900)' in bodies[5], 'mixed clocks')
    require('if !lit && mv < 1200' in bodies[16] and 'if lit && mv > 1800' in bodies[16], 'inverted thresholds')
    for index in [0,1,2,3,4,5,6,11,13,14,15,16]:
        require(not any(v in bodies[index] for v in ('wait_ms(', 'wait_us(', 'was_pressed()')),
                f'unexpected blocking operation in case {index}')

    # Compile the unedited suggestions against the exact Liyab host library.
    lib_target = out / 'kit'
    subprocess.run(['cargo','build','--frozen','--manifest-path',ROOT / 'crates/liyab-core/kit/Cargo.toml',
                    '--target-dir', lib_target], cwd=ROOT, env=env, check=True, timeout=480)
    crate = lib_target / 'debug' / 'libliyab.rlib'
    code = ['#![no_std]', '#![allow(unused)]', 'use liyab::prelude::*;']
    for i, example in enumerate(examples):
        code.append(f'fn generated_{i}(mut board: Board) {{\n{example}\n}}')
    rust = out / 'generated.rs'
    rust.write_text('\n'.join(code), encoding='utf-8')
    subprocess.run(['rustc','--edition=2024','--crate-type=lib',rust,'--extern',f'liyab={crate}',
                    '-L',f'dependency={lib_target / "debug" / "deps"}', '-o', out / 'generated.rlib'],
                   cwd=ROOT, env=env, check=True, timeout=180)

    # Only run the two closed, reviewed scheduler patterns, with synthetic inputs.
    require(station.count('loop {') == 1 and 'wait_ms' not in station, 'not a cooperative loop')
    bounded = station.replace('loop {', 'for tick in 0..=1300 { NOW.with(|n| n.set(tick));')
    harness = r"""
use std::cell::Cell;
thread_local! { static NOW: Cell<u32> = const { Cell::new(0) }; }
fn now() -> u32 { NOW.with(|n| n.get()) }
struct Every { next: u32, period: u32 }
impl Every {
    fn ms(period:u32) -> Self { Self { next: period, period } }
    fn is_due(&mut self) -> bool {
        if now() < self.next { return false; }
        self.next += self.period;
        true
    }
}
struct Input;
impl Input { #[allow(non_snake_case)] fn milVolts(&mut self) -> u32 { now() } }
struct Led(Vec<u32>);
impl Led { fn toggle(&mut self) { self.0.push(now()); } }
fn milsec() -> u64 { u64::from(now()) }
struct Button(usize);
impl Button { fn is_pressed(&mut self) -> bool { self.0 += 1; (33..=67).contains(&now()) } }
struct Board { led: Led, button: Button }
const ANALOG: u8 = 0;
impl Board { fn analog(&mut self,_:u8) -> Input { Input } }
fn main() {
    let mut board = Board { led: Led(vec![]), button: Button(0) };
""" + bounded + r"""
    assert_eq!(board.led.0, [650, 1300]);
    assert_eq!(board.button.0, 1301);
    NOW.with(|n| n.set(0));
""" + stream + r"""
    let mut sent = Vec::new();
    for ms in 0..=1000 {
        NOW.with(|n| n.set(ms));
        poll_sample(&mut due, now, |bytes| {
            sent.push(u32::from_be_bytes(bytes.try_into().unwrap()));
            Ok::<(), ()>(())
        }).unwrap();
    }
    assert_eq!(sent, [250,500,750,1000]);
    NOW.with(|n| n.set(1250));
    assert_eq!(poll_sample(&mut due, now, |_| Err("closed")), Err("closed"));
}
"""
    sim_source = out / 'simulation.rs'
    sim_exe = out / 'simulation.exe'
    sim_source.write_text(harness, encoding='utf-8')
    subprocess.run(['rustc','--edition=2024',sim_source,'-o',sim_exe],cwd=out,env=env,check=True,timeout=180)
    result = subprocess.run([sim_exe],cwd=out,env=env,capture_output=True,check=True,timeout=10,text=True)
    expected = ['pressed'] + [f'{n} mV' for n in range(100,1301,100)]
    require(result.stdout.splitlines() == expected, 'wrong sensor timestamps or button count')

    # Compile the same complete starter the IDE offers, retaining all statements and types.
    # Only the device entry attribute and global entry name are replaced in this host library.
    starters = ['#![no_std]', '#![allow(dead_code)]', 'use liyab::prelude::*;']
    for index, case in enumerate(records):
        command = [checker, 'ask', case['question'], '--board', case['board'], '--practice']
        run = subprocess.run(command, cwd=ROOT, env=env, capture_output=True, timeout=40,
                             text=True, encoding='utf-8')
        if 'WebSocket' in case['question']:
            require(run.returncode != 0, 'incomplete WebSocket adapter promoted to a sketch')
            continue
        require(run.returncode == 0, f'no practice sketch for {index}: {case["question"]}')
        main = run.stdout.partition('#[entry]\n')[2]
        require(main.startswith('fn main() -> ! {') and main.count('loop {') == 1,
                f'entry or loop count wrong for {index}')
        require(all(line.strip() in main for line in case['body'].splitlines()),
                f'changed generated statements in {index}')
        require('unsafe' not in main and 'include!' not in main, 'unexpected operation')
        starters.append(main.replace('fn main()', f'fn exercise_{index}()', 1))
    practice = out / 'practice.rs'
    practice.write_text('\n'.join(starters), encoding='utf-8')
    subprocess.run(['rustc', '--edition=2024', '--crate-type=lib', '-Dwarnings', practice,
                    '--extern', f'liyab={crate}', '-L', f'dependency={lib_target / "debug" / "deps"}',
                    '-o',out / 'practice.rlib'], cwd=ROOT, env=env, check=True, timeout=180)

    # Feed complete logical ticks to the actual emitted state transitions. Verify start-up
    # bias, stable contact edges, reports, deadband, pause/resume and the last falling edge.
    def steps(body, end, stride=1):
        require(body.count('loop {') == 1, 'not a single cooperative loop')
        marker = f'for tick in (0..={end}_u64).step_by({stride}) {{ CLOCK.with(|c| c.set(tick));'
        return body.replace('loop {', marker)

    behavior = r"""
use std::cell::Cell;
thread_local! { static CLOCK: Cell<u64> = const { Cell::new(0) }; }
fn microsec() -> u64 { CLOCK.with(|c| c.get()) }
fn milsec() -> u64 { microsec() / 1000 }
const ANALOG: u8 = 0;
struct Every { period: u64, next: u64 }
impl Every {
    fn ms(ms: u32) -> Self { Self { period: u64::from(ms), next: milsec()+u64::from(ms) } }
    fn is_due(&mut self) -> bool {
        let now = milsec();
        if now < self.next { return false; }
        self.next += self.period;
        if self.next <= now { self.next = now + self.period; }
        true
    }
}
struct Input(fn(u64) -> u32);
impl Input { #[allow(non_snake_case)] fn milVolts(&mut self) -> u32 { (self.0)(milsec()) } }
struct Output(Vec<(u64,bool)>);
impl Output {
    fn on(&mut self) { self.0.push((microsec(),true)); }
    fn off(&mut self) { self.0.push((microsec(),false)); }
}
struct Button(fn(u64)->bool);
impl Button { fn is_pressed(&mut self)->bool { (self.0)(milsec()) } }
struct Board { input:fn(u64)->u32, led: Output, button:Button }
impl Board {
    fn analog(&mut self,_:u8)-> Input { Input(self.input) }
    fn new(input:fn(u64)->u32, press:fn(u64)->bool)->Self {
        CLOCK.with(|c| c.set(0));
        Self { input, led:Output(vec![]), button:Button(press) }
    }
}
fn main() {
    let mut board = Board::new(|ms| ms as u32, |_|false);
""" + steps(bodies[13],100_000,1000) + r"""
    let mut board = Board::new(|ms| match ms {
        10=>2200,20=>2300,30=>2200,40=>2000,50=>1800,60=>1799,70=>1800,_=>2300
    }, |_|false);
""" + steps(bodies[14],80_000,1000) + r"""
    assert_eq!(board.led.0,[(0,false),(20000,true),(60000,false),(80000,true)]);
    let mut board = Board::new(|ms| if ms < 600 {2500} else {1500},
        |ms| matches!(ms, 240..=320 | 720..=780));
""" + steps(bodies[2],1_300_000,1000) + r"""
    assert_eq!(board.led.0,[(0,false),(20000,true),(800000,false)]);
    let mut board = Board::new(|_|0, |ms| matches!(ms,10..=13 | 40..=41 | 44..=120 | 200..=310));
""" + steps(bodies[3],400_000,1000) + r"""
    let mut board = Board::new(|_|0, |_|false);
""" + steps(bodies[15],12_000,50) + r"""
    assert_eq!(board.led.0,[(0,true),(300,false),(2000,true),(2300,false),(4000,true),(4300,false)]);
""" + bodies[9] + r"""
    assert_eq!(to_mv(0),Some(0));
    assert_eq!(to_mv(512),Some(1652));
    assert_eq!(to_mv(1023),Some(3300));
    assert_eq!(to_mv(1024),None);
""" + bodies[8] + '\n' + bodies[10] + '\n}\n'
    harness_file = out / 'behavior.rs'
    harness_bin = out / 'behavior.exe'
    harness_file.write_text(behavior, encoding='utf-8')
    subprocess.run(['rustc','--edition=2024',harness_file,'-o',harness_bin],cwd=out,env=env,check=True,timeout=180)
    observed = subprocess.run([harness_bin],cwd=out,env=env,capture_output=True,text=True,timeout=12)
    require(observed.returncode == 0, observed.stderr[:460])
    expected = [f'{mv} mV' for mv in [15,25,45,65,85,2200,2300,2200,2000,1800,1799,1800,2300,2250,1500]]
    expected.extend(['presses: 1','presses: 1','presses: 2','presses: 2','Some(3300)','00101010','00FF'])
    require(observed.stdout.splitlines() == expected, f'wrong behavior: {observed.stdout.splitlines()}')
    print(f'{len(starters)-3} complete practice entries compiled; 5 additional timed simulations passed.')

    training = ROOT / 'crates' / 'liyab-core' / 'training'
    digest = hashlib.sha256((training/'intents.tsv').read_bytes() + (training/'timing.tsv').read_bytes()).hexdigest()
    import datetime
    stamp = datetime.datetime.now(datetime.timezone.utc).isoformat(timespec='seconds')
    summary = dict(time=stamp, corpus=digest, generated=len(examples), sketches=len(starters)-3, verified_schedules=7)
    receipt = dict(summary, questions=records)
    (out / 'practice.json').write_text(json.dumps(receipt, indent=2), encoding='utf-8')
    with (out / 'practice-history.jsonl').open('a', encoding='utf-8') as history:
        history.write(json.dumps(summary) + '\n')
    print(f'{len(examples)} generated examples compiled against the kit. Seven simulated schedules passed.')


if __name__ == '__main__':
    main()
    coach_checks()
