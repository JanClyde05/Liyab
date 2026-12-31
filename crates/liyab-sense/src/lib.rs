//! The networks of Lia and the tables they made: what reads a sentence and gives its numbers, and what keeps
//! the numbers of the notes, of the questions that were graded, and of the lessons.
//!
//! It is a crate of its own for one reason. Nearly all the time that Lia thinks goes into the few functions
//! that multiply rows of numbers, and a build for tests leaves such functions a hundred times slower than they
//! can be. `Cargo.toml` of the workspace has this crate made fast in every build, so that a test may ask her
//! five hundred questions. It holds no weights: the program that uses it hands them over
//! (`liyab_core::sense`).
//!
//! The encoder is all-MiniLM-L6-v2 of sentence-transformers (Apache License 2.0), a network of six layers
//! that gives 384 numbers for a sentence, so that two sentences that mean the same give nearly the same
//! numbers. The judge has the same six layers and reads a question and a note together. Both run here, in
//! Rust, on the computer, with nothing sent anywhere.

use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

/// How many numbers the encoder gives for a sentence.
pub const WIDTH: usize = 384;

/// A question is read up to its first 254 word pieces, with the two marks around them, as
/// sentence-transformers reads it.
const MOST_PIECES: usize = 256;

/// A word longer than this is one unknown piece, as in BERT.
const LONGEST_WORD: usize = 100;

/// A question and a note are read together up to this many word pieces, as the judge was trained.
pub const CHECKED_PIECES: usize = 160;

#[derive(Deserialize)]
struct Header {
    source: String,
    revision: String,
    weights_sha256: String,
    config: Config,
    tensors: Vec<Entry>,
    vocab: Span,
}

#[derive(Deserialize)]
struct Config {
    hidden_size: usize,
    num_hidden_layers: usize,
    num_attention_heads: usize,
    intermediate_size: usize,
    max_position_embeddings: usize,
    vocab_size: usize,
    layer_norm_eps: f64,
}

#[derive(Deserialize)]
struct Entry {
    name: String,
    shape: Vec<usize>,
    offset: usize,
    /// Whether each number is one of 255 steps, with the size of a step for every row before them.
    /// Otherwise the numbers are float16.
    #[serde(default)]
    steps: bool,
}

#[derive(Deserialize)]
struct Span {
    offset: usize,
    length: usize,
}

/// One layer of the network: attention, then a wider layer and back.
struct Layer {
    query: Linear,
    key: Linear,
    value: Linear,
    out: Linear,
    after_attention: Norm,
    widen: Linear,
    narrow: Linear,
    after_widening: Norm,
}

/// Rows of weights, as the file has them.
enum Rows {
    /// Read from float16 into numbers of 32 bits.
    Whole(Vec<f32>),
    /// Left where they lie: a byte for each, one of 255 steps, and the size of a step for each row. That is a
    /// quarter of the room, in the program and in memory, and moves the word of the judge by less than its
    /// training does from one evening to the next.
    Steps { of: &'static [u8], step: Vec<f32> },
}

/// Weights as PyTorch keeps them: a row for each output.
struct Linear {
    weight: Rows,
    bias: Vec<f32>,
    inputs: usize,
}

struct Norm {
    weight: Vec<f32>,
    bias: Vec<f32>,
}

/// The vectors of the words, left in the file.
enum Table {
    Halves(&'static [u8]),
    Steps { of: &'static [u8], step: Vec<f32> },
}

impl Table {
    /// The numbers of one word.
    fn row(&self, at: usize, width: usize) -> Vec<f32> {
        match self {
            Self::Halves(bytes) => halves(&bytes[at * width * 2..(at + 1) * width * 2]),
            Self::Steps { of, step } => {
                of[at * width..(at + 1) * width].iter().map(|byte| f32::from(byte.cast_signed()) * step[at]).collect()
            }
        }
    }
}

/// The size of a step for each row, and the rows after them, as a file has them.
fn steps_of(raw: &'static [u8], rows: usize) -> (Vec<f32>, &'static [u8]) {
    let (step, of) = raw.split_at(rows * 4);
    let step = step.chunks_exact(4).map(|four| f32::from_le_bytes(four.try_into().expect("four bytes"))).collect();
    (step, of)
}

/// The network and its words.
pub struct Encoder {
    /// Where it comes from, and the SHA-256 of its float32 weights.
    pub source: String,
    pub revision: String,
    pub weights_sha256: String,
    vocab: HashMap<String, u32>,
    unknown: u32,
    begin: u32,
    end: u32,
    /// The table of word vectors stays in the file as it is: a question uses a few rows.
    words: Table,
    positions: Vec<f32>,
    /// Two rows: the first sentence of a pair, and the second.
    kinds: Vec<f32>,
    first_norm: Norm,
    layers: Vec<Layer>,
    heads: usize,
    epsilon: f32,
    /// Round 15: a checker has a head that reads the first row: pooled, then one number.
    pooler: Option<Linear>,
    classifier: Option<Linear>,
    /// Round 29: the last few texts with their numbers. A question of a few words was read five times on its way to an answer and a
    /// sentence seven times, since it is looked at from several sides.
    recent: Mutex<Vec<(String, Vec<f32>)>>,
}

fn half(bits: u16) -> f32 {
    let sign = u32::from(bits >> 15) << 31;
    let exponent = u32::from((bits >> 10) & 0x1f);
    let mantissa = u32::from(bits & 0x3ff);
    let value = match (exponent, mantissa) {
        (0, 0) => sign,
        (0, _) => {
            // A subnormal number: shift until the leading one stands where it would.
            let mut exponent = 127 - 15 + 1;
            let mut mantissa = mantissa;
            while mantissa & 0x400 == 0 {
                mantissa <<= 1;
                exponent -= 1;
            }
            sign | (exponent << 23) | ((mantissa & 0x3ff) << 13)
        }
        (0x1f, _) => sign | 0x7f80_0000 | (mantissa << 13),
        _ => sign | ((exponent + 127 - 15) << 23) | (mantissa << 13),
    };
    f32::from_bits(value)
}

fn halves(bytes: &[u8]) -> Vec<f32> {
    bytes
        .chunks_exact(2)
        .map(|pair| half(u16::from_le_bytes([pair[0], pair[1]])))
        .collect()
}

fn to_half(value: f32) -> u16 {
    // Round to nearest, ties to even, as numpy's astype(float16) does.
    let bits = value.to_bits();
    let sign = ((bits >> 16) & 0x8000) as u16;
    let exponent = ((bits >> 23) & 0xff) as i32;
    let mantissa = bits & 0x7f_ffff;
    if exponent == 0xff {
        return sign | 0x7c00 | if mantissa != 0 { 0x200 } else { 0 };
    }
    let unbiased = exponent - 127;
    if unbiased > 15 {
        return sign | 0x7c00;
    }
    if unbiased >= -14 {
        let mut half_exponent = (unbiased + 15) as u32;
        let mut half_mantissa = mantissa >> 13;
        let rest = mantissa & 0x1fff;
        if rest > 0x1000 || (rest == 0x1000 && half_mantissa & 1 == 1) {
            half_mantissa += 1;
            if half_mantissa == 0x400 {
                half_mantissa = 0;
                half_exponent += 1;
                if half_exponent == 0x1f {
                    return sign | 0x7c00;
                }
            }
        }
        return sign | ((half_exponent as u16) << 10) | half_mantissa as u16;
    }
    if unbiased < -25 {
        return sign;
    }
    // A subnormal half: the leading one joins the mantissa.
    let full = mantissa | 0x80_0000;
    let shift = (-14 - unbiased + 13) as u32;
    let mut half_mantissa = full >> shift;
    let rest = full & ((1 << shift) - 1);
    let halfway = 1 << (shift - 1);
    if rest > halfway || (rest == halfway && half_mantissa & 1 == 1) {
        half_mantissa += 1;
    }
    sign | half_mantissa as u16
}

/// The sum of the products of two rows of numbers. Nearly all the time of a reading goes
/// here, so where the processor has them it is done eight numbers at a time with a multiply
/// and add in one step (AVX2 and FMA, in every processor made for a desktop since about 2015),
/// found when the program runs: the program itself still starts on any 64-bit processor.
pub fn dot(a: &[f32], b: &[f32]) -> f32 {
    #[cfg(target_arch = "x86_64")]
    {
        if std::arch::is_x86_feature_detected!("avx2") && std::arch::is_x86_feature_detected!("fma") {
            // SAFETY: both features were just found in the processor this runs on.
            return unsafe { dot_wide(a, b) };
        }
    }
    dot_plain(a, b)
}

fn dot_plain(a: &[f32], b: &[f32]) -> f32 {
    let mut lanes = [0.0f32; 8];
    for (x, y) in a.chunks_exact(8).zip(b.chunks_exact(8)) {
        for lane in 0..8 {
            lanes[lane] += x[lane] * y[lane];
        }
    }
    let done = a.len().min(b.len()) / 8 * 8;
    let mut sum: f32 = lanes.iter().sum();
    for index in done..a.len().min(b.len()) {
        sum += a[index] * b[index];
    }
    sum
}

/// `dot` with four sums of eight numbers each, so that the processor's two multiply-and-add
/// units are both kept busy.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2,fma")]
unsafe fn dot_wide(a: &[f32], b: &[f32]) -> f32 {
    use std::arch::x86_64::{
        _mm256_add_ps, _mm256_fmadd_ps, _mm256_loadu_ps, _mm256_setzero_ps, _mm256_storeu_ps,
    };
    let length = a.len().min(b.len());
    let (from_a, from_b) = (a.as_ptr(), b.as_ptr());
    // SAFETY: every read below is of eight numbers that begin before `length - 7`, or of one
    // number before `length`, and both rows hold at least `length` numbers.
    unsafe {
        let mut sums = [_mm256_setzero_ps(); 4];
        let mut at = 0;
        while at + 32 <= length {
            for (lane, sum) in sums.iter_mut().enumerate() {
                let x = _mm256_loadu_ps(from_a.add(at + 8 * lane));
                let y = _mm256_loadu_ps(from_b.add(at + 8 * lane));
                *sum = _mm256_fmadd_ps(x, y, *sum);
            }
            at += 32;
        }
        while at + 8 <= length {
            sums[0] = _mm256_fmadd_ps(_mm256_loadu_ps(from_a.add(at)), _mm256_loadu_ps(from_b.add(at)), sums[0]);
            at += 8;
        }
        let both = _mm256_add_ps(_mm256_add_ps(sums[0], sums[1]), _mm256_add_ps(sums[2], sums[3]));
        let mut parts = [0.0f32; 8];
        _mm256_storeu_ps(parts.as_mut_ptr(), both);
        let mut sum: f32 = parts.iter().sum();
        while at < length {
            sum += *from_a.add(at) * *from_b.add(at);
            at += 1;
        }
        sum
    }
}

/// How many threads read a text of so many word pieces: one for a short question, where
/// starting threads costs more than it saves, and otherwise one for every sixteen pieces, up
/// to the processors of the computer and to four. `LIYAB_SENSE_THREADS` sets another most: 1
/// keeps every reading on the thread that asked for it. The numbers come out the same either
/// way, since a row is worked out the same whoever works it out.
fn workers(rows: usize) -> usize {
    static MOST: OnceLock<usize> = OnceLock::new();
    let most = *MOST.get_or_init(|| {
        let asked = std::env::var("LIYAB_SENSE_THREADS").ok().and_then(|text| text.trim().parse::<usize>().ok());
        let processors = std::thread::available_parallelism().map_or(1, |count| count.get());
        asked.unwrap_or(4).clamp(1, processors.max(1))
    });
    (rows / 16).clamp(1, most)
}

/// Does `work` on each share of `out` (so many numbers a share, the last one perhaps
/// shorter), telling it which share it is: on this thread when there is one share, and with a
/// thread more for every further share.
fn shared<W: Fn(usize, &mut [f32]) + Sync>(out: &mut [f32], a_share: usize, work: W) {
    let mut shares = out.chunks_mut(a_share.max(1)).enumerate();
    let Some((first, mine)) = shares.next() else {
        return;
    };
    std::thread::scope(|scope| {
        for (index, theirs) in shares {
            let work = &work;
            scope.spawn(move || work(index, theirs));
        }
        work(first, mine);
    });
}

/// The attention for the rows from `first` on: in each of its heads a row takes from every row what that row carries, the more the
/// better that row answers what this one asks for. `read` holds for every row what it asks for, what it answers to and what it carries,
/// side by side. Round 29: what the rows answer to and carry in one head is laid close together first. It lay five kilobytes apart
/// before, and a third of the time of a reading went into waiting for it.
fn attend(read: &[f32], heads: usize, first: usize, out: &mut [f32]) {
    let (width, triple, size) = (WIDTH, 3 * WIDTH, WIDTH / heads);
    let rows = read.len() / triple;
    let scale = 1.0 / (size as f32).sqrt();
    let (mut answers, mut carries, mut weights) = (vec![0.0f32; rows * size], vec![0.0f32; rows * size], vec![0.0f32; rows]);
    for head in 0..heads {
        let at = head * size;
        for (row, (answer, carry)) in answers.chunks_exact_mut(size).zip(carries.chunks_exact_mut(size)).enumerate() {
            answer.copy_from_slice(&read[row * triple + width + at..][..size]);
            carry.copy_from_slice(&read[row * triple + 2 * width + at..][..size]);
        }
        for (local, out) in out.chunks_exact_mut(width).enumerate() {
            let asked = &read[(first + local) * triple + at..][..size];
            take(asked, &answers, &carries, scale, &mut weights, &mut out[at..at + size]);
        }
    }
}

/// What one row takes in one head.
fn take(asked: &[f32], answers: &[f32], carries: &[f32], scale: f32, weights: &mut [f32], out: &mut [f32]) {
    #[cfg(target_arch = "x86_64")]
    {
        let is_whole = asked.len() == HEAD && out.len() == HEAD && answers.len() == weights.len() * HEAD && carries.len() == answers.len();
        if is_whole && std::arch::is_x86_feature_detected!("avx2") && std::arch::is_x86_feature_detected!("fma") {
            // SAFETY: both features were just found in the processor this runs on, and the rows are as long as they have to be.
            unsafe { take_wide(asked, answers, carries, scale, weights, out) };
            return;
        }
    }
    let size = asked.len();
    let mut most = f32::NEG_INFINITY;
    for (weight, answer) in weights.iter_mut().zip(answers.chunks_exact(size)) {
        *weight = dot(asked, answer) * scale;
        most = most.max(*weight);
    }
    let mut total = 0.0;
    for weight in weights.iter_mut() {
        *weight = (*weight - most).exp();
        total += *weight;
    }
    out.fill(0.0);
    for (weight, carry) in weights.iter().zip(carries.chunks_exact(size)) {
        let portion = weight / total;
        for (into, from) in out.iter_mut().zip(carry) {
            *into += portion * from;
        }
    }
}

/// How many numbers a row has in one head of the networks Lia reads with.
const HEAD: usize = 32;

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2,fma")]
unsafe fn take_wide(asked: &[f32], answers: &[f32], carries: &[f32], scale: f32, weights: &mut [f32], out: &mut [f32]) {
    use std::arch::x86_64::{
        _mm256_castps256_ps128, _mm256_div_ps, _mm256_extractf128_ps, _mm256_fmadd_ps, _mm256_hadd_ps, _mm256_loadu_ps, _mm256_mul_ps,
        _mm256_set1_ps, _mm256_setzero_ps, _mm256_storeu_ps, _mm256_sub_ps, _mm_add_ps, _mm_storeu_ps,
    };
    let rows = weights.len();
    let (from, all) = (asked.as_ptr(), answers.as_ptr());
    // SAFETY: `asked` and `out` hold HEAD numbers, `answers` and `carries` hold HEAD for every weight, and every read and write lies in one of them.
    unsafe {
        let wanted = [_mm256_loadu_ps(from), _mm256_loadu_ps(from.add(8)), _mm256_loadu_ps(from.add(16)), _mm256_loadu_ps(from.add(24))];
        let mut row = 0;
        // Four rows at a time: a sum of eight numbers for each, and from those four numbers.
        while row + 4 <= rows {
            let mut sums = [_mm256_setzero_ps(); 4];
            for (lane, wanted) in wanted.iter().enumerate() {
                for (other, sum) in sums.iter_mut().enumerate() {
                    *sum = _mm256_fmadd_ps(*wanted, _mm256_loadu_ps(all.add((row + other) * HEAD + 8 * lane)), *sum);
                }
            }
            let paired = _mm256_hadd_ps(_mm256_hadd_ps(sums[0], sums[1]), _mm256_hadd_ps(sums[2], sums[3]));
            _mm_storeu_ps(weights.as_mut_ptr().add(row), _mm_add_ps(_mm256_castps256_ps128(paired), _mm256_extractf128_ps(paired, 1)));
            row += 4;
        }
        while row < rows {
            weights[row] = dot(asked, &answers[row * HEAD..(row + 1) * HEAD]);
            row += 1;
        }
        let most = weights.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        let mut at = 0;
        while at + 8 <= rows {
            let place = weights.as_mut_ptr().add(at);
            _mm256_storeu_ps(place, exp_wide(_mm256_mul_ps(_mm256_sub_ps(_mm256_loadu_ps(place), _mm256_set1_ps(most)), _mm256_set1_ps(scale))));
            at += 8;
        }
        for weight in &mut weights[at..] {
            *weight = ((*weight - most) * scale).exp();
        }
        let total: f32 = weights.iter().sum();
        let mut sums = [_mm256_setzero_ps(); 4];
        for (row, weight) in weights.iter().enumerate() {
            let portion = _mm256_set1_ps(*weight);
            for (lane, sum) in sums.iter_mut().enumerate() {
                *sum = _mm256_fmadd_ps(portion, _mm256_loadu_ps(carries.as_ptr().add(row * HEAD + 8 * lane)), *sum);
            }
        }
        for (lane, sum) in sums.iter().enumerate() {
            _mm256_storeu_ps(out.as_mut_ptr().add(8 * lane), _mm256_div_ps(*sum, _mm256_set1_ps(total)));
        }
    }
}

/// e to the power of eight numbers that are nought or less, to within some 2e-7 of each: the exponent of two is taken out, and a line of the
/// sixth power gives the rest (Cephes, `expf`).
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2,fma")]
fn exp_wide(x: std::arch::x86_64::__m256) -> std::arch::x86_64::__m256 {
    use std::arch::x86_64::{
        _mm256_add_epi32, _mm256_add_ps, _mm256_castsi256_ps, _mm256_cvtps_epi32, _mm256_floor_ps, _mm256_fmadd_ps, _mm256_fnmadd_ps, _mm256_max_ps, _mm256_mul_ps, _mm256_set1_epi32,
        _mm256_set1_ps, _mm256_slli_epi32,
    };
    let number = |value: f32| _mm256_set1_ps(value);
    let x = _mm256_max_ps(x, number(-87.0));
    let twos = _mm256_floor_ps(_mm256_fmadd_ps(x, number(std::f32::consts::LOG2_E), number(0.5)));
    let rest = _mm256_fnmadd_ps(twos, number(-2.121_944_4e-4), _mm256_fnmadd_ps(twos, number(0.693_359_4), x));
    let mut line = number(1.987_569_1e-4);
    for part in [1.398_199_9e-3, 8.333_452e-3, 4.166_579_6e-2, 1.666_666_5e-1, 0.5] {
        line = _mm256_fmadd_ps(line, rest, number(part));
    }
    let line = _mm256_fmadd_ps(_mm256_mul_ps(line, rest), rest, _mm256_add_ps(rest, number(1.0)));
    let power = _mm256_slli_epi32(_mm256_add_epi32(_mm256_cvtps_epi32(twos), _mm256_set1_epi32(127)), 23);
    _mm256_mul_ps(line, _mm256_castsi256_ps(power))
}

/// The sums of the products of a row of weights with each of three rows of values that stand one after another. The weights are
/// fetched once for the three, and the sums come out to the bit as `dot` has them.
fn dot_three(weights: &[f32], values: &[f32]) -> [f32; 3] {
    let length = weights.len();
    #[cfg(target_arch = "x86_64")]
    {
        if length % 32 == 0 && values.len() >= 3 * length && std::arch::is_x86_feature_detected!("avx2") && std::arch::is_x86_feature_detected!("fma") {
            // SAFETY: both features were just found in the processor this runs on, the rows are a whole number of blocks long, and
            // there are three of them.
            return unsafe { dot_three_wide(weights, values) };
        }
    }
    [0, 1, 2].map(|row| dot(weights, &values[row * length..(row + 1) * length]))
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2,fma")]
unsafe fn dot_three_wide(weights: &[f32], values: &[f32]) -> [f32; 3] {
    use std::arch::x86_64::{_mm256_add_ps, _mm256_fmadd_ps, _mm256_loadu_ps, _mm256_setzero_ps, _mm256_storeu_ps};
    let length = weights.len();
    let (from, rows) = (weights.as_ptr(), values.as_ptr());
    // SAFETY: `length` is a multiple of 32 and `values` holds three rows of it, so every read of eight numbers lies inside.
    unsafe {
        let mut sums = [[_mm256_setzero_ps(); 4]; 3];
        let mut at = 0;
        while at < length {
            for lane in 0..4 {
                let weight = _mm256_loadu_ps(from.add(at + 8 * lane));
                for (row, sums) in sums.iter_mut().enumerate() {
                    sums[lane] = _mm256_fmadd_ps(weight, _mm256_loadu_ps(rows.add(row * length + at + 8 * lane)), sums[lane]);
                }
            }
            at += 32;
        }
        sums.map(|sums| {
            let mut parts = [0.0f32; 8];
            _mm256_storeu_ps(parts.as_mut_ptr(), _mm256_add_ps(_mm256_add_ps(sums[0], sums[1]), _mm256_add_ps(sums[2], sums[3])));
            parts.iter().sum()
        })
    }
}

impl Linear {
    /// Every row of `x` (`rows` of `inputs` numbers) times the weights, plus the bias.
    fn apply(&self, x: &[f32], rows: usize) -> Vec<f32> {
        let outputs = self.bias.len();
        let mut y = vec![0.0; rows * outputs];
        self.fill(x, &mut y, outputs, 0);
        y
    }

    /// Every row of `x` times the weights, plus the bias, into `y`, whose rows are `stride`
    /// numbers long: the result goes into each row from `offset` on. A few rows are taken
    /// at a time, so that they stay in the processor's nearest memory while every row of
    /// weights passes over them. Weights that are steps are made into numbers once for all of
    /// them (Round 29).
    fn fill(&self, x: &[f32], y: &mut [f32], stride: usize, offset: usize) {
        let together = if self.inputs > 2 * WIDTH { 6 } else { 15 };
        let mut wide = vec![0.0f32; self.inputs];
        for (block, into) in x.chunks(together * self.inputs).zip(y.chunks_mut(together * stride)) {
            match &self.weight {
                Rows::Whole(weight) => {
                    for (output, weights) in weight.chunks_exact(self.inputs).enumerate() {
                        pass_over(weights, 1.0, self.bias[output], block, &mut into[offset + output..], stride);
                    }
                }
                Rows::Steps { of, step } => {
                    for ((output, steps), step) in of.chunks_exact(self.inputs).enumerate().zip(step) {
                        widen(steps, &mut wide);
                        pass_over(&wide, *step, self.bias[output], block, &mut into[offset + output..], stride);
                    }
                }
            }
        }
    }
}

/// Bytes made into numbers.
fn widen(steps: &[u8], wide: &mut [f32]) {
    #[cfg(target_arch = "x86_64")]
    {
        if std::arch::is_x86_feature_detected!("avx2") {
            // SAFETY: the feature was just found in the processor this runs on.
            unsafe { widen_wide(steps, wide) };
            return;
        }
    }
    for (number, step) in wide.iter_mut().zip(steps) {
        *number = f32::from(step.cast_signed());
    }
}

/// The same lines, with eight numbers at a time where the compiler sees that it may.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
fn widen_wide(steps: &[u8], wide: &mut [f32]) {
    for (number, step) in wide.iter_mut().zip(steps) {
        *number = f32::from(step.cast_signed());
    }
}

/// One row of weights and a few rows of values: each sum goes into the column of `into`, a `stride` apart.
fn pass_over(weights: &[f32], step: f32, bias: f32, block: &[f32], into: &mut [f32], stride: usize) {
    let threes = block.chunks_exact(3 * weights.len());
    let rest = threes.remainder();
    let mut at = 0;
    for three in threes {
        for sum in dot_three(weights, three) {
            into[at] = bias + step * sum;
            at += stride;
        }
    }
    for values in rest.chunks_exact(weights.len()) {
        into[at] = bias + step * dot(weights, values);
        at += stride;
    }
}

impl Norm {
    fn apply(&self, x: &mut [f32], epsilon: f32) {
        let width = self.weight.len();
        for row in x.chunks_exact_mut(width) {
            let mean = row.iter().sum::<f32>() / width as f32;
            let variance = row.iter().map(|value| (value - mean) * (value - mean)).sum::<f32>() / width as f32;
            let scale = 1.0 / (variance + epsilon).sqrt();
            for ((value, weight), bias) in row.iter_mut().zip(&self.weight).zip(&self.bias) {
                *value = (*value - mean) * scale * weight + bias;
            }
        }
    }
}

/// The error function, to within 1.2e-7 everywhere (Numerical Recipes, erfc by Chebyshev
/// fitting): GELU is x times the share of a normal curve below x.
fn erf(x: f64) -> f64 {
    let z = x.abs();
    let t = 1.0 / (1.0 + 0.5 * z);
    let tail = t
        * (-z * z - 1.265_512_23
            + t * (1.000_023_68
                + t * (0.374_091_96
                    + t * (0.096_784_18
                        + t * (-0.186_288_06
                            + t * (0.278_868_07
                                + t * (-1.135_203_98 + t * (1.488_515_87 + t * (-0.822_152_23 + t * 0.170_872_77)))))))))
            .exp();
    if x >= 0.0 {
        1.0 - tail
    } else {
        tail - 1.0
    }
}

/// GELU: x times the share of a normal curve below x.
fn gelu_of(x: f64) -> f64 {
    0.5 * x * (1.0 + erf(x / std::f64::consts::SQRT_2))
}

/// GELU of every number, read from a table: a reading works it out more than a million
/// times. The table holds it from -8 to 8 in steps of 1/512, and a straight line between two
/// entries is within 5e-7 of it. Below -8 it is nought and above 8 it is x, to within 1e-13.
fn gelu(values: &mut [f32]) {
    const REACH: f32 = 8.0;
    const STEPS: f32 = 512.0;
    static TABLE: OnceLock<Vec<f32>> = OnceLock::new();
    let table = TABLE.get_or_init(|| {
        (0..=(2.0 * REACH * STEPS) as usize)
            .map(|index| gelu_of(f64::from(index as f32 / STEPS - REACH)) as f32)
            .collect()
    });
    for value in values {
        let x = *value;
        *value = if x <= -REACH {
            0.0
        } else if x >= REACH {
            x
        } else {
            // The place in the table is worked out in f64: in f32 it would be a thousandth
            // of a step off, which is more than the straight line is.
            let place = (f64::from(x) + f64::from(REACH)) * f64::from(STEPS);
            let index = (place as usize).min(table.len() - 2);
            table[index] + (table[index + 1] - table[index]) * (place - index as f64) as f32
        };
    }
}

/// Whether a character is a mark of punctuation as BERT splits them: every mark of ASCII
/// that is not a letter, a figure or a space, and the punctuation of Unicode.
fn punctuation(letter: char) -> bool {
    let code = letter as u32;
    if letter.is_ascii() {
        return matches!(code, 33..=47 | 58..=64 | 91..=96 | 123..=126);
    }
    matches!(
        code,
        0xA1 | 0xA7 | 0xAB | 0xB6 | 0xB7 | 0xBB | 0xBF | 0x37E | 0x387 | 0x55A..=0x55F | 0x589 | 0x58A
            | 0x5BE | 0x5C0 | 0x5C3 | 0x5C6 | 0x5F3 | 0x5F4 | 0x609 | 0x60A | 0x60C | 0x60D | 0x61B
            | 0x61E | 0x61F | 0x66A..=0x66D | 0x6D4 | 0x964 | 0x965 | 0x970 | 0xE4F | 0xE5A | 0xE5B
            | 0x2010..=0x2027 | 0x2030..=0x2043 | 0x2045..=0x2051 | 0x2053..=0x205E | 0x207D | 0x207E
            | 0x208D | 0x208E | 0x2308..=0x230B | 0x2329 | 0x232A | 0x2768..=0x2775 | 0x27C5 | 0x27C6
            | 0x27E6..=0x27EF | 0x2983..=0x2998 | 0x29D8..=0x29DB | 0x29FC | 0x29FD | 0x2CF9..=0x2CFC
            | 0x2CFE | 0x2CFF | 0x2E00..=0x2E2E | 0x2E30..=0x2E4F | 0x3001..=0x3003 | 0x3008..=0x3011
            | 0x3014..=0x301F | 0x3030 | 0x303D | 0x30A0 | 0x30FB | 0xFE10..=0xFE19 | 0xFE30..=0xFE52
            | 0xFE54..=0xFE61 | 0xFE63 | 0xFE68 | 0xFE6A | 0xFE6B | 0xFF01..=0xFF03 | 0xFF05..=0xFF0A
            | 0xFF0C..=0xFF0F | 0xFF1A | 0xFF1B | 0xFF1F | 0xFF20 | 0xFF3B..=0xFF3D | 0xFF3F | 0xFF5B
            | 0xFF5D | 0xFF5F..=0xFF65
    )
}

/// The ideographs BERT puts spaces around, so that each is a word.
fn ideograph(letter: char) -> bool {
    matches!(
        letter as u32,
        0x4E00..=0x9FFF | 0x3400..=0x4DBF | 0x20000..=0x2A6DF | 0x2A700..=0x2B73F | 0x2B740..=0x2B81F
            | 0x2B820..=0x2CEAF | 0xF900..=0xFAFF | 0x2F800..=0x2FA1F
    )
}

/// Characters BERT drops: controls, the marks of format that cannot be seen, and the
/// characters of private use.
fn dropped(letter: char) -> bool {
    if matches!(letter, '\t' | '\n' | '\r') {
        return false;
    }
    letter == '\0'
        || letter == '\u{FFFD}'
        || letter.is_control()
        || matches!(
            letter as u32,
            0xAD | 0x200B..=0x200F | 0x202A..=0x202E | 0x2060..=0x2064 | 0xFEFF | 0xE000..=0xF8FF
        )
}

/// A Latin letter without its accent, as decomposing it and dropping the mark gives. Only
/// Latin-1 and Latin Extended-A are known here: letters further on keep their accents, and
/// a question in English seldom holds one.
fn unaccented(letter: char) -> char {
    const LATIN1: &str = "AAAAAA\u{C6}CEEEEIIII\u{D0}NOOOOO\u{D7}\u{D8}UUUUY\u{DE}\u{DF}aaaaaa\u{E6}ceeeeiiii\u{F0}nooooo\u{F7}\u{F8}uuuuy\u{FE}y";
    const EXTENDED: &str = "AaAaAaCcCcCcCcDd\u{110}\u{111}EeEeEeEeEeGgGgGgGgHh\u{126}\u{127}IiIiIiIiI\u{131}\u{132}\u{133}JjKk\u{138}LlLlLl\u{13F}\u{140}\u{141}\u{142}NnNnNn\u{149}\u{14A}\u{14B}OoOoOo\u{152}\u{153}RrRrRrSsSsSsSsTtTt\u{166}\u{167}UuUuUuUuUuUuWwYyYZzZzZz\u{17F}";
    let code = letter as u32;
    match code {
        0xC0..=0xFF => LATIN1.chars().nth((code - 0xC0) as usize).unwrap_or(letter),
        0x100..=0x17F => EXTENDED.chars().nth((code - 0x100) as usize).unwrap_or(letter),
        _ => letter,
    }
}

/// The combining marks, which decomposing a letter leaves and BERT then drops.
fn combining(letter: char) -> bool {
    matches!(letter as u32, 0x300..=0x36F | 0x1AB0..=0x1AFF | 0x1DC0..=0x1DFF | 0x20D0..=0x20FF | 0xFE20..=0xFE2F)
}

/// The words of a text as BERT's uncased tokenizer cuts them, before word pieces.
pub fn words(text: &str) -> Vec<String> {
    let mut cleaned = String::with_capacity(text.len() + 8);
    for letter in text.chars() {
        if dropped(letter) {
            continue;
        }
        if letter.is_whitespace() {
            cleaned.push(' ');
        } else if ideograph(letter) {
            cleaned.push(' ');
            cleaned.push(letter);
            cleaned.push(' ');
        } else if !combining(letter) {
            for small in unaccented(letter).to_lowercase() {
                if !combining(small) {
                    cleaned.push(small);
                }
            }
        }
    }
    let mut found = Vec::new();
    for word in cleaned.split(' ').filter(|word| !word.is_empty()) {
        let mut current = String::new();
        for letter in word.chars() {
            if punctuation(letter) {
                if !current.is_empty() {
                    found.push(std::mem::take(&mut current));
                }
                found.push(letter.to_string());
            } else {
                current.push(letter);
            }
        }
        if !current.is_empty() {
            found.push(current);
        }
    }
    found
}

impl Encoder {
    /// A network from the bytes of its file, which `tools/make_sense.py` writes. The bytes are kept: the words,
    /// and the weights of a file with steps, are read where they lie.
    pub fn read(bytes: &'static [u8]) -> Result<Self, String> {
        if !matches!(bytes.get(..8), Some(b"LSEN0001" | b"LSEN0002")) {
            return Err("not a sense file".into());
        }
        let length = u32::from_le_bytes(bytes[8..12].try_into().unwrap()) as usize;
        let header: Header = serde_json::from_slice(&bytes[12..12 + length]).map_err(|error| error.to_string())?;
        let data = &bytes[12 + length..];
        let config = &header.config;
        let width = config.hidden_size;
        if width != WIDTH || config.num_attention_heads == 0 || width % config.num_attention_heads != 0 {
            return Err(format!("a network of width {width}"));
        }
        let mut tensors: HashMap<String, (&[usize], &'static [u8], bool)> = HashMap::new();
        for entry in &header.tensors {
            let count: usize = entry.shape.iter().product();
            let long = if entry.steps { 4 * entry.shape[0] + count } else { 2 * count };
            let raw = data
                .get(entry.offset..entry.offset + long)
                .ok_or_else(|| format!("{} runs past the end", entry.name))?;
            let name = entry.name.strip_prefix("bert.").unwrap_or(&entry.name).to_string();
            tensors.insert(name, (entry.shape.as_slice(), raw, entry.steps));
        }
        let find = |name: &str, shape: &[usize]| -> Result<(&'static [u8], bool), String> {
            let (found, raw, steps) = tensors.get(name).ok_or_else(|| format!("{name} is missing"))?;
            if *found != shape {
                return Err(format!("{name} is {found:?}, not {shape:?}"));
            }
            Ok((*raw, *steps))
        };
        let take = |name: &str, shape: &[usize]| -> Result<&'static [u8], String> {
            match find(name, shape)? {
                (raw, false) => Ok(raw),
                (_, true) => Err(format!("{name} is in steps, and only tables of weights may be")),
            }
        };
        let linear = |name: &str, outputs: usize, inputs: usize| -> Result<Linear, String> {
            let weight = match find(&format!("{name}.weight"), &[outputs, inputs])? {
                (raw, false) => Rows::Whole(halves(raw)),
                (raw, true) => {
                    let (step, of) = steps_of(raw, outputs);
                    Rows::Steps { of, step }
                }
            };
            Ok(Linear { weight, bias: halves(take(&format!("{name}.bias"), &[outputs])?), inputs })
        };
        let norm = |name: &str| -> Result<Norm, String> {
            Ok(Norm {
                weight: halves(take(&format!("{name}.weight"), &[width])?),
                bias: halves(take(&format!("{name}.bias"), &[width])?),
            })
        };
        let wide = config.intermediate_size;
        let mut layers = Vec::new();
        for number in 0..config.num_hidden_layers {
            let at = format!("encoder.layer.{number}");
            layers.push(Layer {
                query: linear(&format!("{at}.attention.self.query"), width, width)?,
                key: linear(&format!("{at}.attention.self.key"), width, width)?,
                value: linear(&format!("{at}.attention.self.value"), width, width)?,
                out: linear(&format!("{at}.attention.output.dense"), width, width)?,
                after_attention: norm(&format!("{at}.attention.output.LayerNorm"))?,
                widen: linear(&format!("{at}.intermediate.dense"), wide, width)?,
                narrow: linear(&format!("{at}.output.dense"), width, wide)?,
                after_widening: norm(&format!("{at}.output.LayerNorm"))?,
            });
        }
        let vocab_bytes = data
            .get(header.vocab.offset..header.vocab.offset + header.vocab.length)
            .ok_or("the words run past the end")?;
        let vocab_text = std::str::from_utf8(vocab_bytes).map_err(|error| error.to_string())?;
        let vocab: HashMap<String, u32> = vocab_text
            .lines()
            .enumerate()
            .map(|(index, word)| (word.to_string(), index as u32))
            .collect();
        if vocab.len() != config.vocab_size {
            return Err(format!("{} words, not {}", vocab.len(), config.vocab_size));
        }
        let special = |word: &str| vocab.get(word).copied().ok_or_else(|| format!("{word} is not a word of it"));
        let kinds = halves(take("embeddings.token_type_embeddings.weight", &[2, width])?);
        let head = |name: &str, outputs: usize| -> Result<Option<Linear>, String> {
            if tensors.contains_key(&format!("{name}.weight")) {
                linear(name, outputs, width).map(Some)
            } else {
                Ok(None)
            }
        };
        let pooler = head("pooler.dense", width)?;
        let classifier = head("classifier", 1)?;
        let words = match find("embeddings.word_embeddings.weight", &[config.vocab_size, width])? {
            (raw, false) => Table::Halves(raw),
            (raw, true) => {
                let (step, of) = steps_of(raw, config.vocab_size);
                Table::Steps { of, step }
            }
        };
        Ok(Self {
            unknown: special("[UNK]")?,
            begin: special("[CLS]")?,
            end: special("[SEP]")?,
            words,
            positions: halves(take(
                "embeddings.position_embeddings.weight",
                &[config.max_position_embeddings, width],
            )?),
            kinds,
            first_norm: norm("embeddings.LayerNorm")?,
            layers,
            heads: config.num_attention_heads,
            epsilon: config.layer_norm_eps as f32,
            pooler,
            classifier,
            recent: Mutex::default(),
            vocab,
            source: header.source,
            revision: header.revision,
            weights_sha256: header.weights_sha256,
        })
    }

    /// Whether it has the head of a judge, and `check` gives a number.
    pub fn is_a_judge(&self) -> bool {
        self.pooler.is_some() && self.classifier.is_some()
    }

    /// The words it has a number of their own for. The others it reads in pieces.
    pub fn whole_words(&self) -> impl Iterator<Item = &str> {
        self.vocab.keys().map(String::as_str).filter(|word| !word.starts_with(['#', '[']))
    }

    /// The word pieces of a text, as BERT's uncased tokenizer cuts them, without the marks.
    fn word_pieces(&self, text: &str, most: usize) -> Vec<u32> {
        let mut ids = Vec::new();
        for word in words(text) {
            if ids.len() >= most {
                break;
            }
            let letters: Vec<(usize, char)> = word.char_indices().collect();
            if letters.len() > LONGEST_WORD {
                ids.push(self.unknown);
                continue;
            }
            let mut found = Vec::new();
            let mut start = 0;
            while start < letters.len() {
                let mut end = letters.len();
                let mut piece = None;
                while start < end {
                    let from = letters[start].0;
                    let to = letters.get(end).map_or(word.len(), |(at, _)| *at);
                    let text = &word[from..to];
                    let id = if start > 0 {
                        self.vocab.get(&format!("##{text}"))
                    } else {
                        self.vocab.get(text)
                    };
                    if let Some(id) = id {
                        piece = Some(*id);
                        break;
                    }
                    end -= 1;
                }
                match piece {
                    Some(id) => {
                        found.push(id);
                        start = end;
                    }
                    None => {
                        found = vec![self.unknown];
                        break;
                    }
                }
            }
            ids.extend(found);
        }
        ids.truncate(most);
        ids
    }

    /// The word pieces of a text, between the marks that begin and end a sentence.
    pub fn pieces(&self, text: &str) -> Vec<u32> {
        let mut ids = vec![self.begin];
        ids.extend(self.word_pieces(text, MOST_PIECES - 2));
        ids.push(self.end);
        ids
    }

    /// Round 15: two texts as one input, as the tokenizer of a cross-encoder joins them: the marks,
    /// the first text, a mark, the second, a mark; the second text's pieces are of the second kind.
    /// When both are too long for `most` pieces, the longer one is cut first, as the tokenizer's
    /// "longest first" does.
    pub fn pair(&self, first: &str, second: &str, most: usize) -> (Vec<u32>, Vec<u32>) {
        let room = most - 3;
        let mut a = self.word_pieces(first, usize::MAX);
        let mut b = self.word_pieces(second, usize::MAX);
        if a.len() + b.len() > room {
            // The shorter is kept whole when it fills at most half; otherwise each gets half.
            let short = a.len().min(b.len());
            let (keep_short, keep_long) = if short <= room / 2 {
                (short, room - short)
            } else {
                (room / 2, room / 2 + room % 2)
            };
            if a.len() <= b.len() {
                a.truncate(keep_short);
                b.truncate(keep_long);
            } else {
                a.truncate(keep_long);
                b.truncate(keep_short);
            }
        }
        let mut ids = vec![self.begin];
        ids.extend(&a);
        ids.push(self.end);
        let mut kinds = vec![0; ids.len()];
        ids.extend(&b);
        ids.push(self.end);
        kinds.resize(ids.len(), 1);
        (ids, kinds)
    }

    /// The 384 numbers of a text, of length one.
    pub fn embed(&self, text: &str) -> Vec<f32> {
        const KEPT: usize = 8;
        let read_before = |recent: &Vec<(String, Vec<f32>)>| recent.iter().find(|(of, _)| of == text).map(|(_, numbers)| numbers.clone());
        if let Some(numbers) = self.recent.lock().ok().and_then(|recent| read_before(&recent)) {
            return numbers;
        }
        let numbers = self.read_anew(text);
        if let Ok(mut recent) = self.recent.lock() {
            if recent.len() >= KEPT {
                recent.remove(0);
            }
            recent.push((text.to_string(), numbers.clone()));
        }
        numbers
    }

    fn read_anew(&self, text: &str) -> Vec<f32> {
        let ids = self.pieces(text);
        let kinds = vec![0; ids.len()];
        let x = self.hidden(&ids, &kinds, workers(ids.len()));
        let width = WIDTH;
        let mut pooled = vec![0.0f32; width];
        for row in x.chunks_exact(width) {
            for (into, from) in pooled.iter_mut().zip(row) {
                *into += from;
            }
        }
        let length = pooled.iter().map(|value| value * value).sum::<f32>().sqrt();
        for value in &mut pooled {
            *value /= length;
        }
        pooled
    }

    /// Round 15: how strongly the network, if it is a judge, holds that the passage answers the
    /// question: one number, above zero for yes. `None` for an encoder without a head. It is worked
    /// out on the thread that asks: there are several passages to a question, and each has a thread
    /// of its own. Four threads for one passage waited for each other eighteen times, which on a
    /// computer with other work to do took ten times as long.
    pub fn check(&self, question: &str, passage: &str) -> Option<f32> {
        let (pooler, classifier) = (self.pooler.as_ref()?, self.classifier.as_ref()?);
        let (ids, kinds) = self.pair(question, passage, CHECKED_PIECES);
        let x = self.hidden(&ids, &kinds, 1);
        let mut first = pooler.apply(&x[..WIDTH], 1);
        for value in &mut first {
            *value = value.tanh();
        }
        Some(classifier.apply(&first, 1)[0])
    }

    /// The numbers of every word piece after the last layer, a row of 384 for each. A long
    /// text is read by several threads: each takes a share of the rows, since every step but
    /// the attention is the work of one row, and in the attention each row only reads the others.
    fn hidden(&self, ids: &[u32], kinds: &[u32], threads: usize) -> Vec<f32> {
        let rows = ids.len();
        let width = WIDTH;
        let mut x = vec![0.0f32; rows * width];
        for (row, (id, kind)) in ids.iter().zip(kinds).enumerate() {
            let word = self.words.row(*id as usize, width);
            let position = &self.positions[row * width..(row + 1) * width];
            let kind = &self.kinds[*kind as usize * width..(*kind as usize + 1) * width];
            for column in 0..width {
                x[row * width + column] = word[column] + position[column] + kind[column];
            }
        }
        self.first_norm.apply(&mut x, self.epsilon);
        // The rows each thread takes.
        let share = rows.div_ceil(threads);
        for layer in &self.layers {
            // What each row asks for, answers to and carries: three rows of 384 side by side.
            let (asks, answers, carries) = (0, width, 2 * width);
            let triple = 3 * width;
            let mut read = vec![0.0f32; rows * triple];
            shared(&mut read, share * triple, |index, part| {
                let from = &x[index * share * width..][..part.len() / 3];
                layer.query.fill(from, part, triple, asks);
                layer.key.fill(from, part, triple, answers);
                layer.value.fill(from, part, triple, carries);
            });
            // The attention: in each of its heads a row takes from every row what that row
            // carries, the more the better that row answers what this one asks for.
            let mut context = vec![0.0f32; rows * width];
            shared(&mut context, share * width, |index, part| attend(&read, self.heads, index * share, part));
            // The rest of the layer, row by row: what was attended to is added to the row,
            // then a wider layer and back, added again.
            let wide = layer.widen.bias.len();
            let mut next = vec![0.0f32; rows * width];
            shared(&mut next, share * width, |index, part| {
                let from = index * share * width..index * share * width + part.len();
                let mut attended = vec![0.0f32; part.len()];
                layer.out.fill(&context[from.clone()], &mut attended, width, 0);
                for (into, before) in attended.iter_mut().zip(&x[from]) {
                    *into += before;
                }
                layer.after_attention.apply(&mut attended, self.epsilon);
                let mut widened = vec![0.0f32; part.len() / width * wide];
                layer.widen.fill(&attended, &mut widened, wide, 0);
                gelu(&mut widened);
                layer.narrow.fill(&widened, part, width, 0);
                for (into, before) in part.iter_mut().zip(&attended) {
                    *into += before;
                }
                layer.after_widening.apply(part, self.epsilon);
            });
            x = next;
        }
        x
    }
}

/// The numbers of every declared question, and whose question each is.
pub struct Declared {
    /// The SHA-256 of the weights of the encoder that made them.
    pub model: String,
    /// The SHA-256 of the declared questions, in order, each on a line of its own.
    pub texts: String,
    owners: Vec<String>,
    of: Vec<u16>,
    vectors: Vec<f32>,
}

#[derive(Deserialize, serde::Serialize)]
struct DeclaredHeader {
    model: String,
    texts: String,
    owners: Vec<String>,
    of: Vec<u16>,
}

/// The SHA-256 of declared questions, in order, each on a line of its own.
pub fn texts_sha256(declared: &[(String, String)]) -> String {
    let mut hash = Sha256::new();
    for (owner, text) in declared {
        hash.update(owner.as_bytes());
        hash.update(b"\t");
        hash.update(text.as_bytes());
        hash.update(b"\n");
    }
    format!("{:x}", hash.finalize())
}

impl Declared {
    pub fn read(bytes: &[u8]) -> Option<Self> {
        if bytes.get(..8) != Some(b"LDEC0001") {
            return None;
        }
        let length = u32::from_le_bytes(bytes.get(8..12)?.try_into().ok()?) as usize;
        let header: DeclaredHeader = serde_json::from_slice(bytes.get(12..12 + length)?).ok()?;
        let vectors = halves(bytes.get(12 + length..)?);
        if vectors.len() != header.of.len() * WIDTH || header.of.iter().any(|&owner| owner as usize >= header.owners.len()) {
            return None;
        }
        Some(Self { model: header.model, texts: header.texts, owners: header.owners, of: header.of, vectors })
    }

    /// The file for these declared questions, as `encoder` reads them.
    pub fn write(encoder: &Encoder, declared: &[(String, String)]) -> Vec<u8> {
        let mut owners: Vec<String> = Vec::new();
        let mut of = Vec::new();
        let mut numbers = Vec::new();
        for (owner, text) in declared {
            let index = match owners.iter().position(|known| known == owner) {
                Some(index) => index,
                None => {
                    owners.push(owner.clone());
                    owners.len() - 1
                }
            };
            of.push(u16::try_from(index).expect("fewer than 65536 owners"));
            for value in encoder.embed(text) {
                numbers.extend_from_slice(&to_half(value).to_le_bytes());
            }
        }
        let header = DeclaredHeader {
            model: encoder.weights_sha256.clone(),
            texts: texts_sha256(declared),
            owners,
            of,
        };
        let encoded = serde_json::to_vec(&header).expect("a header is JSON");
        let mut file = b"LDEC0001".to_vec();
        file.extend_from_slice(&u32::try_from(encoded.len()).unwrap().to_le_bytes());
        file.extend_from_slice(&encoded);
        file.extend_from_slice(&numbers);
        file
    }

    /// How many declared questions there are.
    pub fn len(&self) -> usize {
        self.of.len()
    }

    pub fn is_empty(&self) -> bool {
        self.of.is_empty()
    }

    /// For each owner, how near its nearest declared question is to the question whose
    /// numbers are given, and which of its questions that is (its index among all).
    pub fn nearness(&self, asked: &[f32]) -> HashMap<&str, (f32, usize)> {
        let mut best: HashMap<&str, (f32, usize)> = HashMap::new();
        for (index, (owner, numbers)) in self.of.iter().zip(self.vectors.chunks_exact(WIDTH)).enumerate() {
            let score = dot(asked, numbers);
            let entry = best.entry(self.owners[*owner as usize].as_str()).or_insert((f32::NEG_INFINITY, index));
            if score > entry.0 {
                *entry = (score, index);
            }
        }
        best
    }

    /// Round 20: how near every declared question is to the one whose numbers are given, in order.
    pub fn nearness_of_each(&self, asked: &[f32]) -> Vec<f32> {
        self.vectors.chunks_exact(WIDTH).map(|numbers| dot(asked, numbers)).collect()
    }

    /// The numbers of one declared question.
    pub fn vector(&self, index: usize) -> &[f32] {
        &self.vectors[index * WIDTH..(index + 1) * WIDTH]
    }

    /// Whose declared question this is.
    pub fn owner(&self, index: usize) -> &str {
        &self.owners[self.of[index] as usize]
    }
}

/// Round 20: what was learned from questions that were graded. For every note what it says, and
/// for every question that was asked in a study which notes help with it, all in the numbers of the
/// encoder.
///
/// The questions and the grades are `training/taught.tsv`. `liyab-check taught` works out their
/// numbers into `answers/taught.bin`, and a test holds that file to the notes and the grades as they
/// are now.
pub struct Taught {
    /// The SHA-256 of the weights of the encoder that made the numbers.
    pub model: String,
    /// The SHA-256 of what they were made from: see [`taught_sha256`].
    pub texts: String,
    /// The notes by their ids, in the order of `says`.
    pub notes: Vec<String>,
    says: Rounded,
    asked: Coarse,
    /// For each note the questions it was graded for: which one, and how surely it helps.
    graded: Vec<Vec<(usize, f32)>>,
}

/// Behind the header stand the rows of the notes ([`Rounded`]), those of the questions ([`Coarse`]), and
/// the grades: for every question how many it has, one byte, and for each of them the number of the note in
/// two bytes and how surely it helps in hundredths.
#[derive(Deserialize, serde::Serialize)]
struct TaughtHeader {
    model: String,
    texts: String,
    notes: Vec<String>,
    asked: usize,
}

/// Many rows of numbers of the encoder, each number rounded to one of 255 steps. A row takes 388
/// bytes and not 1,536, and how near two rows are moves by less than two in a thousand.
struct Rounded {
    steps: Vec<i8>,
    /// How large a step of each row is.
    step: Vec<f32>,
}

impl Rounded {
    /// Adds the bytes of one row: its step and then its numbers.
    fn write(row: &[f32], file: &mut Vec<u8>) {
        let most = row.iter().fold(0.0f32, |most, number| most.max(number.abs()));
        let step = if most > 0.0 { most / 127.0 } else { 1.0 };
        file.extend_from_slice(&step.to_le_bytes());
        file.extend(row.iter().map(|number| (number / step).round() as i8).map(i8::cast_unsigned));
    }

    fn read(bytes: &[u8]) -> Self {
        let mut rows = Self { steps: Vec::with_capacity(bytes.len()), step: Vec::new() };
        for row in bytes.chunks_exact(Self::BYTES) {
            let (step, numbers) = row.split_at(4);
            rows.step.push(f32::from_le_bytes(step.try_into().expect("four bytes")));
            rows.steps.extend(numbers.iter().map(|byte| byte.cast_signed()));
        }
        rows
    }

    /// The bytes of a row in the file.
    const BYTES: usize = 4 + WIDTH;

    fn len(&self) -> usize {
        self.step.len()
    }

    /// How near each row is to one whose numbers are given.
    fn nearness(&self, asked: &[f32]) -> Vec<f32> {
        // The other side in finer steps, small enough that the sum of a row stays in 32 bits.
        let most = asked.iter().fold(1e-9f32, |most, number| most.max(number.abs()));
        let fine = most / 8191.0;
        let asked: Vec<i16> = asked.iter().map(|number| (number / fine).round() as i16).collect();
        self.steps
            .chunks_exact(WIDTH)
            .zip(&self.step)
            .map(|(row, step)| {
                let sum: i32 = row.iter().zip(&asked).map(|(one, other)| i32::from(*one) * i32::from(*other)).sum();
                sum as f32 * step * fine
            })
            .collect()
    }
}

/// Many rows of numbers of the encoder with two numbers in a byte, each one of fifteen steps. Round 21 has
/// a hundred thousand questions beside a new one, and in this way they take 20 MB and not 40. How near two rows
/// are moves by half a hundredth, and no answer got worse by it.
struct Coarse {
    /// The first half of a row stands in the lower half of its bytes, and the second half in the upper one.
    pairs: Vec<u8>,
    step: Vec<f32>,
}

impl Coarse {
    /// The steps to each side of nothing, and what is added to keep a number above it.
    const MOST: i8 = 7;
    const HALF: usize = WIDTH / 2;
    /// The bytes of a row in the file.
    const BYTES: usize = 4 + Self::HALF;

    /// Adds the bytes of one row: its step and then its numbers.
    fn write(row: &[f32], file: &mut Vec<u8>) {
        let most = row.iter().fold(0.0f32, |most, number| most.max(number.abs()));
        let step = if most > 0.0 { most / f32::from(Self::MOST) } else { 1.0 };
        file.extend_from_slice(&step.to_le_bytes());
        let of = |number: f32| ((number / step).round() as i8 + Self::MOST).cast_unsigned();
        let (first, second) = row.split_at(Self::HALF);
        file.extend(first.iter().zip(second).map(|(one, other)| of(*one) | of(*other) << 4));
    }

    fn read(bytes: &[u8]) -> Self {
        let mut rows = Self { pairs: Vec::with_capacity(bytes.len()), step: Vec::new() };
        for row in bytes.chunks_exact(Self::BYTES) {
            let (step, pairs) = row.split_at(4);
            rows.step.push(f32::from_le_bytes(step.try_into().expect("four bytes")));
            rows.pairs.extend_from_slice(pairs);
        }
        rows
    }

    /// How near one row is to the numbers that are given.
    fn near_of(&self, at: usize, asked: &[f32]) -> f32 {
        let row = &self.pairs[at * Self::HALF..(at + 1) * Self::HALF];
        let (first, second) = asked.split_at(Self::HALF);
        let of = |half: u8| f32::from(half.cast_signed() - Self::MOST);
        let sum: f32 = row.iter().zip(first.iter().zip(second)).map(|(pair, (one, other))| of(pair & 15) * one + of(pair >> 4) * other).sum();
        sum * self.step[at]
    }

    fn len(&self) -> usize {
        self.step.len()
    }

    /// How near each row is to one whose numbers are given.
    fn nearness(&self, asked: &[f32]) -> Vec<f32> {
        let most = asked.iter().fold(1e-9f32, |most, number| most.max(number.abs()));
        let fine = most / 8191.0;
        let asked: Vec<i16> = asked.iter().map(|number| (number / fine).round() as i16).collect();
        let (first, second) = asked.split_at(Self::HALF);
        // What was added to every number is taken off again for the whole row at once.
        let added = i32::from(Self::MOST) * asked.iter().map(|number| i32::from(*number)).sum::<i32>();
        self.pairs
            .chunks_exact(Self::HALF)
            .zip(&self.step)
            .map(|(row, step)| {
                let sum: i32 = row
                    .iter()
                    .zip(first.iter().zip(second))
                    .map(|(pair, (one, other))| {
                        i32::from(pair & 15) * i32::from(*one) + i32::from(pair >> 4) * i32::from(*other)
                    })
                    .sum();
                (sum - added) as f32 * step * fine
            })
            .collect()
    }
}

/// Round 29: a step from the numbers of one kind of text to those of another: a whole sentence is moved towards the short question in
/// it. What is stored stays where it is. It is a table of whole numbers that is added to the numbers themselves, with a scale for each row.
pub struct Step {
    /// The SHA-256 of the weights of the encoder it was learned with.
    pub model: String,
    scale: Vec<f32>,
    table: Vec<i8>,
}

#[derive(Deserialize)]
struct StepHeader {
    model: String,
}

impl Step {
    pub fn read(bytes: &[u8]) -> Option<Self> {
        if bytes.get(..8) != Some(b"LSTEP001") {
            return None;
        }
        let length = u32::from_le_bytes(bytes.get(8..12)?.try_into().ok()?) as usize;
        let header: StepHeader = serde_json::from_slice(bytes.get(12..12 + length)?).ok()?;
        let rows = bytes.get(12 + length..)?;
        if rows.len() != WIDTH * (4 + WIDTH) {
            return None;
        }
        let (mut scale, mut table) = (Vec::with_capacity(WIDTH), Vec::with_capacity(WIDTH * WIDTH));
        for row in rows.chunks_exact(4 + WIDTH) {
            let (first, numbers) = row.split_at(4);
            scale.push(f32::from_le_bytes(first.try_into().ok()?));
            table.extend(numbers.iter().map(|number| number.cast_signed()));
        }
        Some(Self { model: header.model, scale, table })
    }

    /// The numbers after the step, of length one again.
    pub fn taken(&self, numbers: &[f32]) -> Vec<f32> {
        let added = |row: &[i8], scale: f32| row.iter().zip(numbers).map(|(weight, number)| f32::from(*weight) * number).sum::<f32>() * scale;
        let mut out: Vec<f32> = numbers.iter().zip(self.table.chunks_exact(WIDTH).zip(&self.scale)).map(|(number, (row, scale))| number + added(row, *scale)).collect();
        let length = out.iter().map(|number| number * number).sum::<f32>().sqrt().max(1e-9);
        for number in &mut out {
            *number /= length;
        }
        out
    }
}

/// Round 28: the numbers of many short texts, two of them in a byte ([`Coarse`]): the ways the bank of answers is asked. Which
/// text a row belongs to is told by its place.
pub struct Lines {
    /// The SHA-256 of the weights of the encoder that made them.
    pub model: String,
    /// The SHA-256 of the texts: see [`lines_sha256`].
    pub texts: String,
    rows: Coarse,
}

#[derive(Deserialize, serde::Serialize)]
struct LinesHeader {
    model: String,
    texts: String,
}

/// The SHA-256 of texts, in order, each on a line of its own.
pub fn lines_sha256(texts: &[&str]) -> String {
    let mut hash = Sha256::new();
    for text in texts {
        hash.update(text.as_bytes());
        hash.update(b"\n");
    }
    format!("{:x}", hash.finalize())
}

impl Lines {
    pub fn read(bytes: &[u8]) -> Option<Self> {
        if bytes.get(..8) != Some(b"LROW0001") {
            return None;
        }
        let length = u32::from_le_bytes(bytes.get(8..12)?.try_into().ok()?) as usize;
        let header: LinesHeader = serde_json::from_slice(bytes.get(12..12 + length)?).ok()?;
        let rows = bytes.get(12 + length..)?;
        (rows.len() % Coarse::BYTES == 0).then(|| Self { model: header.model, texts: header.texts, rows: Coarse::read(rows) })
    }

    /// The file for these texts, as `encoder` reads them. There are tens of thousands, so every core of the computer takes a share.
    pub fn write(encoder: &Encoder, texts: &[&str]) -> Vec<u8> {
        let header = LinesHeader { model: encoder.weights_sha256.clone(), texts: lines_sha256(texts) };
        let encoded = serde_json::to_vec(&header).expect("a header is JSON");
        let mut file = b"LROW0001".to_vec();
        file.extend_from_slice(&u32::try_from(encoded.len()).unwrap().to_le_bytes());
        file.extend_from_slice(&encoded);
        let cores = std::thread::available_parallelism().map_or(1, std::num::NonZeroUsize::get);
        let share = texts.len().div_ceil(cores).max(1);
        let parts: Vec<Vec<u8>> = std::thread::scope(|scope| {
            let working: Vec<_> = texts
                .chunks(share)
                .map(|texts| {
                    scope.spawn(move || {
                        let mut part = Vec::with_capacity(texts.len() * Coarse::BYTES);
                        for text in texts {
                            Coarse::write(&encoder.embed(text), &mut part);
                        }
                        part
                    })
                })
                .collect();
            working.into_iter().map(|part| part.join().expect("a text is read")).collect()
        });
        file.extend(parts.concat());
        file
    }

    /// How many texts there are.
    pub fn len(&self) -> usize {
        self.rows.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// How near each text is to the one whose numbers are given, in order.
    pub fn nearness(&self, asked: &[f32]) -> Vec<f32> {
        self.rows.nearness(asked)
    }

    /// How near one of the texts is, by its place.
    pub fn near_of(&self, at: usize, asked: &[f32]) -> f32 {
        self.rows.near_of(at, asked)
    }
}

/// One question of a study, and the notes it was graded with.
#[derive(Clone, Debug, PartialEq)]
pub struct Graded {
    pub question: String,
    pub grades: Vec<(String, f32)>,
}

/// The questions of `training/taught.tsv`: a question, a tab, and `note=0.96` for each grade.
pub fn graded_of(file: &str) -> Vec<Graded> {
    file.lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .filter_map(|line| {
            let (question, grades) = line.split_once('\t')?;
            let grades = grades
                .split(',')
                .filter_map(|grade| {
                    let (note, value) = grade.split_once('=')?;
                    Some((note.to_string(), value.parse().ok()?))
                })
                .collect();
            Some(Graded { question: question.to_string(), grades })
        })
        .collect()
}

/// The SHA-256 of what the numbers are made from: every note with what it says, and every question
/// with its grades.
pub fn taught_sha256(notes: &[(String, String)], graded: &[Graded]) -> String {
    let mut hash = Sha256::new();
    for (id, says) in notes {
        hash.update(format!("{id}\t{says}\n"));
    }
    for one in graded {
        hash.update(format!("{}\t{:?}\n", one.question, one.grades));
    }
    format!("{:x}", hash.finalize())
}

impl Taught {
    pub fn read(bytes: &[u8]) -> Option<Self> {
        if bytes.get(..8) != Some(b"LTAU0003") {
            return None;
        }
        let length = u32::from_le_bytes(bytes.get(8..12)?.try_into().ok()?) as usize;
        let header: TaughtHeader = serde_json::from_slice(bytes.get(12..12 + length)?).ok()?;
        let behind = bytes.get(12 + length..)?;
        let (says, behind) = behind.split_at_checked(header.notes.len() * Rounded::BYTES)?;
        let (asked, mut grades) = behind.split_at_checked(header.asked * Coarse::BYTES)?;
        let mut graded = vec![Vec::new(); header.notes.len()];
        for question in 0..header.asked {
            let (many, rest) = grades.split_first()?;
            let (own, rest) = rest.split_at_checked(usize::from(*many) * 3)?;
            for grade in own.chunks_exact(3) {
                let note = usize::from(u16::from_le_bytes([grade[0], grade[1]]));
                graded.get_mut(note)?.push((question, f32::from(grade[2]) / 100.0));
            }
            grades = rest;
        }
        if !grades.is_empty() {
            return None;
        }
        Some(Self {
            model: header.model,
            texts: header.texts,
            notes: header.notes,
            asked: Coarse::read(asked),
            says: Rounded::read(says),
            graded,
        })
    }

    /// The file for these notes, each with what it says, and these questions, as `encoder` reads
    /// them. A grade of a note that is not there any more is left out.
    pub fn write(encoder: &Encoder, notes: &[(String, String)], graded: &[Graded]) -> Vec<u8> {
        let header = TaughtHeader {
            model: encoder.weights_sha256.clone(),
            texts: taught_sha256(notes, graded),
            notes: notes.iter().map(|(id, _)| id.clone()).collect(),
            asked: graded.len(),
        };
        let encoded = serde_json::to_vec(&header).expect("a header is JSON");
        let mut file = b"LTAU0003".to_vec();
        file.extend_from_slice(&u32::try_from(encoded.len()).unwrap().to_le_bytes());
        file.extend_from_slice(&encoded);
        for (_, says) in notes {
            Rounded::write(&encoder.embed(says), &mut file);
        }
        for one in graded {
            Coarse::write(&encoder.embed(&one.question), &mut file);
        }
        let places: HashMap<&str, u16> =
            notes.iter().enumerate().map(|(at, (id, _))| (id.as_str(), u16::try_from(at).expect("fewer than 65536 notes"))).collect();
        for one in graded {
            let known: Vec<(u16, f32)> =
                one.grades.iter().filter_map(|(note, value)| places.get(note.as_str()).map(|at| (*at, *value))).collect();
            file.push(u8::try_from(known.len()).expect("fewer than 256 grades for a question"));
            for (note, value) in known {
                file.extend_from_slice(&note.to_le_bytes());
                file.push((value * 100.0).round() as u8);
            }
        }
        file
    }

    /// How near what each note says is to a question whose numbers are given.
    pub fn nearness_of_notes(&self, asked: &[f32]) -> Vec<f32> {
        self.says.nearness(asked)
    }

    /// How near each graded question is to one whose numbers are given.
    pub fn nearness_of_questions(&self, asked: &[f32]) -> Vec<f32> {
        self.asked.nearness(asked)
    }

    /// The questions a note was graded for.
    pub fn grades(&self, note: usize) -> &[(usize, f32)] {
        &self.graded[note]
    }

    /// How many questions were graded.
    pub fn questions(&self) -> usize {
        self.asked.len()
    }
}

/// Round 20: what every step of the lessons says, in the numbers of the encoder.
///
/// A row is what the step says, and the same with the title of its lesson before it, half and half:
/// the first tells what is said there, the second what it is said of. `liyab-check steps` writes the
/// file, and a test holds it to the lessons as they are now.
pub struct Spoken {
    /// The SHA-256 of the weights of the encoder that made the numbers.
    pub model: String,
    /// The SHA-256 of the titles and the steps, in order.
    pub texts: String,
    rows: Rounded,
}

#[derive(Deserialize, serde::Serialize)]
struct SpokenHeader {
    model: String,
    texts: String,
}

impl Spoken {
    pub fn read(bytes: &[u8]) -> Option<Self> {
        if bytes.get(..8) != Some(b"LSTE0001") {
            return None;
        }
        let length = u32::from_le_bytes(bytes.get(8..12)?.try_into().ok()?) as usize;
        let header: SpokenHeader = serde_json::from_slice(bytes.get(12..12 + length)?).ok()?;
        let numbers = bytes.get(12 + length..)?;
        if numbers.len() % Rounded::BYTES != 0 {
            return None;
        }
        Some(Self { model: header.model, texts: header.texts, rows: Rounded::read(numbers) })
    }

    /// The numbers of one step: `title` is that of its lesson.
    pub fn row(encoder: &Encoder, title: &str, says: &str) -> Vec<f32> {
        let mut row = encoder.embed(says);
        for (one, other) in row.iter_mut().zip(encoder.embed(&format!("{title}. {says}"))) {
            *one += other;
        }
        let long = row.iter().map(|number| number * number).sum::<f32>().sqrt().max(1e-9);
        row.iter_mut().for_each(|number| *number /= long);
        row
    }

    /// The file for these steps, each with the title of its lesson, as `encoder` reads them.
    pub fn write(encoder: &Encoder, steps: &[(String, String)]) -> Vec<u8> {
        let header = SpokenHeader { model: encoder.weights_sha256.clone(), texts: texts_sha256(steps) };
        let encoded = serde_json::to_vec(&header).expect("a header is JSON");
        let mut file = b"LSTE0001".to_vec();
        file.extend_from_slice(&u32::try_from(encoded.len()).unwrap().to_le_bytes());
        file.extend_from_slice(&encoded);
        for (title, says) in steps {
            Rounded::write(&Self::row(encoder, title, says), &mut file);
        }
        file
    }

    /// How near what each step says is to a question whose numbers are given.
    pub fn nearness(&self, asked: &[f32]) -> Vec<f32> {
        self.rows.nearness(asked)
    }

    /// How many steps there are.
    pub fn len(&self) -> usize {
        self.rows.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// Round 24: which of some subjects a question belongs to, or that it belongs to none of them.
///
/// For each subject there is one line through the numbers of the encoder, for "none" one more, and a softmax over what they
/// give. It learns from a few dozen questions for each subject, where the encoder itself would need thousands, and whoever
/// uses it brings the questions: `docs/research/round24/in_window.py` makes the file.
pub struct Subjects {
    /// The SHA-256 of the weights of the encoder that made the numbers.
    pub model: String,
    pub names: Vec<String>,
    /// A line for each name, and the one of "none" at the end.
    lines: Rounded,
    /// What each line adds by itself.
    adds: Vec<f32>,
}

#[derive(Deserialize)]
struct SubjectsHeader {
    model: String,
    names: Vec<String>,
    adds: Vec<f32>,
}

impl Subjects {
    pub fn read(bytes: &[u8]) -> Option<Self> {
        if bytes.get(..8) != Some(b"LSUB0001") {
            return None;
        }
        let length = u32::from_le_bytes(bytes.get(8..12)?.try_into().ok()?) as usize;
        let header: SubjectsHeader = serde_json::from_slice(bytes.get(12..12 + length)?).ok()?;
        let lines = Rounded::read(bytes.get(12 + length..)?);
        let is_whole = lines.len() == header.names.len() + 1 && header.adds.len() == lines.len();
        is_whole.then_some(Self { model: header.model, names: header.names, lines, adds: header.adds })
    }

    /// How probable each subject is for a question whose numbers are given, and at the end how probable it is that it is none.
    pub fn chances(&self, asked: &[f32]) -> Vec<f32> {
        let scores: Vec<f32> = self.lines.nearness(asked).iter().zip(&self.adds).map(|(score, adds)| score + adds).collect();
        let most = scores.iter().fold(f32::NEG_INFINITY, |most, score| most.max(*score));
        let raised: Vec<f32> = scores.iter().map(|score| (score - most).exp()).collect();
        let sum: f32 = raised.iter().sum();
        raised.iter().map(|one| one / sum).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_question_is_given_to_its_subject_or_to_none() {
        let unit = |at: usize, long: f32| -> Vec<f32> { (0..WIDTH).map(|place| if place == at { long } else { 0.0 }).collect() };
        let head = br#"{"model":"a","names":["one","two"],"adds":[0.0,0.0,1.0]}"#;
        let mut file = b"LSUB0001".to_vec();
        file.extend_from_slice(&u32::try_from(head.len()).unwrap().to_le_bytes());
        file.extend_from_slice(head);
        for line in [unit(0, 9.0), unit(1, 9.0), unit(2, 0.0)] {
            Rounded::write(&line, &mut file);
        }
        let subjects = Subjects::read(&file).expect("the file is whole");
        let first = subjects.chances(&unit(0, 1.0));
        assert!(first[0] > 0.99 && (first.iter().sum::<f32>() - 1.0).abs() < 1e-5, "{first:?}");
        let none = subjects.chances(&unit(7, 1.0));
        assert!(none[2] > none[0] && none[2] > 0.5, "{none:?}");
        assert!(Subjects::read(&file[..file.len() - 1]).is_none() && Subjects::read(b"nothing").is_none());
    }

    #[test]
    fn halves_are_read_and_written_as_numpy_does() {
        for value in [0.0f32, -0.0, 1.0, -2.5, 0.1, 65504.0, 6.1e-5, 5.96e-8, 3.0e-6, -0.000_123, 0.333_333] {
            let bits = to_half(value);
            let back = half(bits);
            let tolerance = value.abs() * 1e-3 + 6e-8;
            assert!((back - value).abs() <= tolerance, "{value}: {back}");
        }
        // Exact cases: 1 + 2^-10 is the next half after 1, and 1 + 2^-11 rounds to even.
        assert_eq!(to_half(1.0 + 1.0 / 1024.0), 0x3c01);
        assert_eq!(to_half(1.0 + 1.0 / 2048.0), 0x3c00);
        assert_eq!(to_half(1.0 + 3.0 / 2048.0), 0x3c02);
        assert_eq!(half(0x0001), 5.960_464_5e-8);
        assert_eq!(to_half(f32::INFINITY), 0x7c00);
    }

    #[test]
    fn numbers_in_steps_are_as_near_as_the_numbers_themselves() {
        // Rows as the encoder makes them: many small numbers, and one length for all.
        let row = |seed: usize| -> Vec<f32> {
            let numbers: Vec<f32> = (0..WIDTH).map(|at| ((at * 37 + seed * 101) as f32 * 0.7).sin()).collect();
            let length = dot(&numbers, &numbers).sqrt();
            numbers.iter().map(|number| number / length).collect()
        };
        let rows: Vec<Vec<f32>> = (0..12).map(row).collect();
        let mut file = Vec::new();
        for one in &rows {
            Rounded::write(one, &mut file);
        }
        assert_eq!(file.len(), rows.len() * Rounded::BYTES);
        let rounded = Rounded::read(&file);
        assert_eq!(rounded.len(), rows.len());
        for asked in &rows {
            for (near, one) in rounded.nearness(asked).iter().zip(&rows) {
                assert!((near - dot(asked, one)).abs() < 2e-3, "{near}: {}", dot(asked, one));
            }
        }
        assert_eq!(Rounded::read(&[]).len(), 0);
        // Two numbers in a byte: half the room, and near enough for the questions beside a new one.
        let mut file = Vec::new();
        for one in &rows {
            Coarse::write(one, &mut file);
        }
        assert_eq!(file.len(), rows.len() * Coarse::BYTES);
        let coarse = Coarse::read(&file);
        assert_eq!(coarse.len(), rows.len());
        for asked in &rows {
            for (near, one) in coarse.nearness(asked).iter().zip(&rows) {
                assert!((near - dot(asked, one)).abs() < 2e-2, "{near}: {}", dot(asked, one));
            }
        }
    }

    #[test]
    fn words_are_cut_as_bert_cuts_them() {
        assert_eq!(words("What's PWM?"), ["what", "'", "s", "pwm", "?"]);
        assert_eq!(words("Café  naïve\tRÉSUMÉ"), ["cafe", "naive", "resume"]);
        assert_eq!(words("a\u{2014}b \u{201c}quoted\u{201d}"), ["a", "\u{2014}", "b", "\u{201c}", "quoted", "\u{201d}"]);
        assert_eq!(words("25°C x²"), ["25°c", "x²"]);
        assert_eq!(words("\u{200b}zero\u{feff}width"), ["zerowidth"]);
        assert_eq!(words("board.led.toggle()"), ["board", ".", "led", ".", "toggle", "(", ")"]);
    }

    #[test]
    fn the_wide_sum_is_the_plain_sum() {
        // Lengths that are and are not whole eights and thirty-twos: a head of the attention
        // (32), a row (384), a wide row (1536), and odd ones.
        for length in [0usize, 1, 7, 8, 9, 31, 32, 33, 47, 384, 1536, 1541] {
            let a: Vec<f32> = (0..length).map(|index| ((index * 37 % 101) as f32 - 50.0) / 64.0).collect();
            let b: Vec<f32> = (0..length).map(|index| ((index * 53 % 89) as f32 - 44.0) / 32.0).collect();
            let exact: f64 = a.iter().zip(&b).map(|(x, y)| f64::from(*x) * f64::from(*y)).sum();
            let size: f64 = a.iter().zip(&b).map(|(x, y)| (f64::from(*x) * f64::from(*y)).abs()).sum();
            let allowed = 1e-5 * size + 1e-6;
            assert!((f64::from(dot_plain(&a, &b)) - exact).abs() <= allowed, "plain, {length}");
            assert!((f64::from(dot(&a, &b)) - exact).abs() <= allowed, "as this processor does it, {length}");
        }
    }

    #[test]
    fn three_rows_at_once_come_out_as_one_by_one() {
        for length in [0usize, 1, 7, 8, 31, 32, 33, 384, 1536, 1541] {
            // Weights as they are after they were steps, and three rows of values one after another.
            let steps: Vec<u8> = (0..length).map(|index| ((index * 71 % 255) as i32 - 127) as i8).map(i8::cast_unsigned).collect();
            let mut weights = vec![0.0; length];
            widen(&steps, &mut weights);
            assert!(steps.iter().zip(&weights).all(|(step, number)| f32::from(step.cast_signed()) == *number));
            let values: Vec<f32> = (0..3 * length).map(|index| ((index * 53 % 89) as f32 - 44.0) / 32.0).collect();
            let each = [0, 1, 2].map(|row| dot(&weights, &values[row * length..(row + 1) * length]));
            assert_eq!(dot_three(&weights, &values).map(f32::to_bits), each.map(f32::to_bits), "{length}");
        }
    }

    /// The attention with eight numbers at a time comes to the same as one number after another.
    #[test]
    fn a_row_takes_the_same_either_way() {
        for rows in [1usize, 3, 4, 7, 8, 9, 40, 101] {
            let number = |index: usize, turn: usize| ((index * turn % 97) as f32 - 48.0) / 40.0;
            let asked: Vec<f32> = (0..HEAD).map(|index| number(index, 31)).collect();
            let answers: Vec<f32> = (0..rows * HEAD).map(|index| number(index, 43)).collect();
            let carries: Vec<f32> = (0..rows * HEAD).map(|index| number(index, 59)).collect();
            let scale = 1.0 / (HEAD as f32).sqrt();
            let sums: Vec<f64> = answers.chunks_exact(HEAD).map(|answer| asked.iter().zip(answer).map(|(x, y)| f64::from(*x) * f64::from(*y)).sum::<f64>() * f64::from(scale)).collect();
            let most = sums.iter().copied().fold(f64::NEG_INFINITY, f64::max);
            let shares: Vec<f64> = sums.iter().map(|sum| (sum - most).exp()).collect();
            let total: f64 = shares.iter().sum();
            let (mut weights, mut out) = (vec![0.0; rows], vec![0.0; HEAD]);
            take(&asked, &answers, &carries, scale, &mut weights, &mut out);
            for (column, taken) in out.iter().enumerate() {
                let exact: f64 = shares.iter().enumerate().map(|(row, share)| share / total * f64::from(carries[row * HEAD + column])).sum();
                assert!((f64::from(*taken) - exact).abs() < 1e-5, "{rows} rows, {column}: {taken}, not {exact}");
            }
        }
    }

    #[test]
    fn the_table_of_gelu_is_close() {
        let mut worst = 0.0f64;
        let mut values: Vec<f32> = (-9000..=9000).map(|index| index as f32 / 997.0).collect();
        let asked = values.clone();
        gelu(&mut values);
        for (x, got) in asked.iter().zip(&values) {
            worst = worst.max((f64::from(*got) - gelu_of(f64::from(*x))).abs());
        }
        assert!(worst < 1e-6, "{worst}");
        let mut ends = [-8.0f32, 8.0, -100.0, 100.0, 0.0, f32::NAN];
        gelu(&mut ends);
        assert_eq!(&ends[..5], &[0.0, 8.0, 0.0, 100.0, 0.0]);
        assert!(ends[5].is_nan());
    }

    #[test]
    fn rows_are_shared_out_whole() {
        // Every share is told which it is, and together they cover everything once.
        for (length, a_share) in [(0usize, 4usize), (10, 4), (12, 4), (3, 8), (9, 1)] {
            let mut out = vec![0.0f32; length];
            shared(&mut out, a_share, |index, part| {
                for (place, value) in part.iter_mut().enumerate() {
                    *value += (index * a_share + place) as f32 + 1.0;
                }
            });
            let want: Vec<f32> = (0..length).map(|place| place as f32 + 1.0).collect();
            assert_eq!(out, want, "{length} in shares of {a_share}");
        }
        assert_eq!(workers(1), 1);
        assert_eq!(workers(15), 1);
        assert!(workers(128) >= 1 && workers(128) <= 4);
    }

    #[test]
    fn the_error_function_is_close() {
        for (x, want) in [(0.0, 0.0), (0.5, 0.520_499_877_8), (1.0, 0.842_700_792_9), (-1.5, -0.966_105_146_5), (3.0, 0.999_977_909_5)] {
            assert!((erf(x) - want).abs() < 2e-7, "{x}: {}", erf(x));
        }
    }
}
