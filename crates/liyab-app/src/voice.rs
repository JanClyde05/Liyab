//! Lia's voice: a bank of mono Ogg recordings and one output line.
//!
//! Nothing here touches the window's thread, nothing speaks in automated runs, and no
//! driver opens before she first speaks: her greeting, a step of a lesson, or a reaction.
//! The line then stays open from one clip to the next, and is closed after a while of
//! silence so that the computer may sleep and a change of headphones is followed.
//!
//! What made her voice break up before this was written (build 7 and earlier):
//!
//! * every clip opened a device stream of its own, with the smallest buffer the system
//!   gives, so the start of a line could be lost while the device woke up;
//! * the thread that fills the buffer ran at ordinary priority: the audio library asks for
//!   a higher one in a way Windows refuses (it hands over the thread's number where the
//!   thread's handle is wanted), so a busy moment was heard as a gap;
//! * a clip that was stopped, paused or replaced went to silence within one sample, which
//!   is a click, and a reaction cut a sentence of a lesson in half and never gave it back;
//! * the recording was stretched to the device's rate by drawing straight lines between
//!   its samples, which adds a rough edge above every s and sh.
//!
//! Now there is one line, a share of a second of sound is kept ready, the thread asks for
//! its priority itself, every beginning and end is a short fade, a reaction waits for the
//! end of a sentence that is nearly over or stays silent, and the stretching is done once
//! per clip with a proper filter before it is played.
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::collections::HashMap;
use std::io::Cursor;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU32, AtomicUsize, Ordering::Relaxed};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

/// The bank as it is built into the program. `build.rs` hands over `assets/lia.bank` when
/// that file is there, and four noughts when it is not: the bank is one large file that
/// is not in the repository, and Liyab has to build without it.
#[cfg(bank_is_linked)]
fn built_in() -> &'static [u8] {
    extern "C" {
        /// The first byte of it, in the object file that `build.rs` gives to the linker.
        static LIA_BANK: u8;
    }
    let bytes = env!("LIA_BANK_BYTES").parse().expect("build.rs says how long the bank is");
    // `build.rs` wrote exactly so many bytes under this name, into a part of the program
    // that is only read.
    unsafe { std::slice::from_raw_parts(std::ptr::addr_of!(LIA_BANK), bytes) }
}
#[cfg(not(bank_is_linked))]
fn built_in() -> &'static [u8] {
    include_bytes!(env!("LIA_BANK"))
}
/// What Lia says in her short lines, by key. The bank holds the same words with their
/// recordings. This small file is in the repository, so that a Liyab built without the
/// bank still shows what she would say. `tools/make_lia.py` writes both.
static WRITTEN: &str = include_str!("../../../assets/lia.words.json");

/// The bank that is used: the one built in, or the file `lia.bank` beside the program or
/// in Liyab's home. With neither, Lia has no voice, and her words are only shown.
fn bank_bytes() -> &'static [u8] {
    static BYTES: OnceLock<&'static [u8]> = OnceLock::new();
    BYTES.get_or_init(|| {
        if built_in().len() > 4 {
            return built_in();
        }
        let beside = std::env::current_exe()
            .ok()
            .and_then(|program| program.parent().map(|folder| folder.join("lia.bank")));
        let at_home = Some(liyab_core::paths::Paths::find().home.join("lia.bank"));
        for place in [beside, at_home].into_iter().flatten() {
            if let Ok(bytes) = std::fs::read(&place) {
                if bytes.len() > 4 {
                    // It is read once and kept for as long as the program runs.
                    return Box::leak(bytes.into_boxed_slice());
                }
            }
        }
        built_in()
    })
}

type Entry = (usize, usize, usize, String);
fn bank() -> &'static (HashMap<String, Entry>, &'static [u8]) {
    static PARTS: OnceLock<(HashMap<String, Entry>, &[u8])> = OnceLock::new();
    PARTS.get_or_init(|| {
        let all = bank_bytes();
        let read = || -> Option<(HashMap<String, Entry>, &'static [u8])> {
            let n = u32::from_le_bytes(all.get(..4)?.try_into().ok()?) as usize;
            let head = all.get(4..4 + n)?;
            let index = serde_json::from_slice(head).ok()?;
            Some((index, &all[4 + n..]))
        };
        // A bank that is not there, or does not read, is no bank: she is silent.
        read().unwrap_or_else(|| (HashMap::new(), &[][..]))
    })
}

fn written() -> &'static HashMap<String, String> {
    static PARSED: OnceLock<HashMap<String, String>> = OnceLock::new();
    PARSED.get_or_init(|| serde_json::from_str(WRITTEN).expect("assets/lia.words.json does not read"))
}

/// Whether Lia can be heard in this program: her recordings are built in, or beside it.
pub fn has_voice() -> bool {
    !bank().0.is_empty()
}

/// The rate every recording is kept at.
const RECORDED: u32 = 24_000;
/// How long a clip takes to come in and to go out, in seconds. Long enough that no step
/// is heard, short enough that no word is lost.
const FADE_IN: f32 = 0.006;
const FADE_OUT: f32 = 0.014;
/// How much sound is kept ready in the device, so that a busy moment is not heard.
const READY_MS: u32 = 60;
/// The line rests after this much silence, so that the computer may sleep. Waking a
/// resting line takes milliseconds; opening one takes a second or more.
const REST_AFTER: Duration = Duration::from_secs(8);
/// A line that rested this long is given back, and the next clip opens a new one: by
/// then the headphones may have changed.
const CLOSE_AFTER: Duration = Duration::from_secs(150);

pub fn words(key: &str) -> Option<&'static str> {
    bank()
        .0
        .get(key)
        .map(|entry| entry.3.as_str())
        .or_else(|| written().get(key).map(String::as_str))
        // A workshop can be studied while narration is being produced. This fallback
        // supplies a caption, never a playback duration or a synthetic audio pass.
        .or_else(|| {
            let (id, n) = key.split_once('/')?;
            let lesson = liyab_core::lessons::find(id)?;
            if !lesson.is_workshop() {
                return None;
            }
            Some(lesson.steps.get(n.parse::<usize>().ok()?)?.say.as_str())
        })
}

/// How long a recording lasts, in seconds, when there is one.
pub fn seconds(key: &str) -> Option<f32> {
    bank().0.get(key).map(|entry| entry.2 as f32 / RECORDED as f32)
}

/// How many ways there are to say a short line: `ok1`, `ok2` and so on.
pub fn variants(prefix: &str) -> usize {
    (1..)
        .take_while(|n| words(&format!("{prefix}{n}")).is_some())
        .count()
}

fn decode(key: &str) -> Result<Vec<f32>, String> {
    let (index, data) = bank();
    let &(offset, n, expected, _) = index.get(key).ok_or("Missing voice clip")?;
    let file = data
        .get(offset..offset + n)
        .ok_or("Incomplete voice clip")?;
    let mut reader =
        lewton::inside_ogg::OggStreamReader::new(Cursor::new(file)).map_err(|e| e.to_string())?;
    if reader.ident_hdr.audio_channels != 1 || reader.ident_hdr.audio_sample_rate != RECORDED {
        return Err("Expected a 24 kHz mono recording".into());
    }
    let mut pcm = Vec::with_capacity(expected);
    while let Some(chunk) = reader.read_dec_packet_itl().map_err(|e| e.to_string())? {
        pcm.extend(chunk.iter().map(|&s| s as f32 / 32768.0));
    }
    Ok(pcm)
}

/// Stretches a recording to the rate of the device with a windowed sinc, so that nothing
/// is added above what the recording holds. Made once for a rate, used for every clip.
pub(crate) struct Stretch {
    up: usize,
    down: usize,
    taps: usize,
    table: Vec<f32>,
}
impl Stretch {
    pub(crate) fn new(from: u32, to: u32) -> Self {
        fn gcd(a: u32, b: u32) -> u32 {
            if b == 0 {
                a
            } else {
                gcd(b, a % b)
            }
        }
        let shared = gcd(from, to).max(1);
        let up = (to / shared) as usize;
        let down = (from / shared) as usize;
        // Where the filter closes, as a share of half the recording's rate. A slower
        // device closes it lower, so that nothing folds back.
        let cutoff = (to as f64 / from as f64).min(1.0) * 0.95;
        let half = (32.0 / cutoff).ceil() as usize;
        let taps = half * 2;
        // A rate that shares almost nothing with 24 kHz would need a table of its own
        // for every sample. It gets straight lines instead (see `run`).
        if up > 1280 || up == down {
            return Self {
                up,
                down,
                taps: 0,
                table: Vec::new(),
            };
        }
        let pi = std::f64::consts::PI;
        let mut table = vec![0f32; up * taps];
        for phase in 0..up {
            let part = phase as f64 / up as f64;
            let row = &mut table[phase * taps..(phase + 1) * taps];
            let mut sum = 0.0f64;
            for (k, cell) in row.iter_mut().enumerate() {
                let t = k as f64 - (half as f64 - 1.0) - part;
                let x = t * cutoff;
                let sinc = if x.abs() < 1e-9 {
                    1.0
                } else {
                    (pi * x).sin() / (pi * x)
                };
                let w = t / half as f64;
                let window = if w.abs() >= 1.0 {
                    0.0
                } else {
                    0.42 + 0.5 * (pi * w).cos() + 0.08 * (2.0 * pi * w).cos()
                };
                let value = cutoff * sinc * window;
                *cell = value as f32;
                sum += value;
            }
            // Every row passes a steady level unchanged.
            for cell in row.iter_mut() {
                *cell = (*cell as f64 / sum) as f32;
            }
        }
        Self {
            up,
            down,
            taps,
            table,
        }
    }

    pub(crate) fn run(&self, pcm: &[f32]) -> Vec<f32> {
        if self.up == self.down {
            return pcm.to_vec();
        }
        let n = pcm.len() * self.up / self.down;
        let mut out = Vec::with_capacity(n);
        if self.taps == 0 {
            let stride = self.down as f64 / self.up as f64;
            for i in 0..n {
                let at = i as f64 * stride;
                let a = pcm.get(at as usize).copied().unwrap_or_default();
                let b = pcm.get(at as usize + 1).copied().unwrap_or(a);
                out.push(a + (b - a) * at.fract() as f32);
            }
            return out;
        }
        let half = self.taps / 2;
        for i in 0..n {
            let place = i * self.down;
            let base = place / self.up;
            let phase = place % self.up;
            let row = &self.table[phase * self.taps..(phase + 1) * self.taps];
            let first = base as isize - (half as isize - 1);
            let mut sum = 0.0f32;
            if first >= 0 && first as usize + self.taps <= pcm.len() {
                // Eight sums side by side: the processor adds them at once.
                let window = &pcm[first as usize..first as usize + self.taps];
                let mut sums = [0.0f32; 8];
                let samples = window.chunks_exact(8);
                let weights = row.chunks_exact(8);
                let rest = samples.remainder().iter().zip(weights.remainder());
                for (sample, weight) in rest {
                    sum += sample * weight;
                }
                for (sample, weight) in samples.zip(weights) {
                    for k in 0..8 {
                        sums[k] += sample[k] * weight[k];
                    }
                }
                sum += sums.iter().sum::<f32>();
            } else {
                for (k, weight) in row.iter().enumerate() {
                    let j = first + k as isize;
                    if j >= 0 && (j as usize) < pcm.len() {
                        sum += pcm[j as usize] * weight;
                    }
                }
            }
            out.push(sum);
        }
        out
    }
}

struct Clip {
    id: u32,
    pcm: Arc<[f32]>,
}

/// What the player, the worker and the device's thread share. The device's thread only
/// reads and writes plain numbers here, and only tries the one lock.
#[derive(Default)]
struct Shared {
    /// The clip the player last asked for. Nought is silence. A clip with another number
    /// that is still sounding is faded out.
    wanted: AtomicU32,
    /// The last clip that played to its end, or was given up.
    ended: AtomicU32,
    paused: AtomicBool,
    failed: AtomicBool,
    /// The device went away. The line is opened again for the next clip.
    broken: AtomicBool,
    /// Plays everything at no loudness. For the check of the line (`--voice-check`).
    hush: AtomicBool,
    /// How far the wanted clip has played, in 65536ths of its length.
    position: AtomicUsize,
    level: AtomicUsize,
    /// The next clip, handed over by the worker.
    next: Mutex<Option<Clip>>,
    // What the check of the line reads.
    calls: AtomicUsize,
    longest_wait_us: AtomicUsize,
    largest_request: AtomicUsize,
    priority: AtomicI32,
    pro_audio: AtomicBool,
}

struct Voice {
    id: u32,
    pcm: Arc<[f32]>,
    at: usize,
    gain: f32,
}

/// Fills the device's buffer. No allocation, no waiting and no freeing happen here: a
/// clip that is over is let go of, and the worker, which holds it too, frees it later.
struct Mixer {
    shared: Arc<Shared>,
    now: Option<Voice>,
    leaving: Vec<Voice>,
    up: f32,
    down: f32,
    lifted: bool,
    last_call: Option<Instant>,
}
impl Mixer {
    fn new(shared: Arc<Shared>, rate: u32) -> Self {
        Self {
            shared,
            now: None,
            leaving: Vec::with_capacity(8),
            up: 1.0 / (FADE_IN * rate as f32),
            down: 1.0 / (FADE_OUT * rate as f32),
            lifted: false,
            last_call: None,
        }
    }

    fn render<T: cpal::Sample + cpal::FromSample<f32>>(&mut self, dest: &mut [T], channels: usize) {
        if !self.lifted {
            self.lifted = true;
            let (priority, pro_audio) = os::lift();
            self.shared.priority.store(priority, Relaxed);
            self.shared.pro_audio.store(pro_audio, Relaxed);
        }
        let called = Instant::now();
        if let Some(last) = self.last_call.replace(called) {
            let wait = called.duration_since(last).as_micros() as usize;
            self.shared.longest_wait_us.fetch_max(wait, Relaxed);
        }
        self.shared.calls.fetch_add(1, Relaxed);
        self.shared
            .largest_request
            .fetch_max(dest.len() / channels.max(1), Relaxed);

        let arrived = match self.shared.next.try_lock() {
            Ok(mut slot) => slot.take(),
            Err(_) => None,
        };
        if let Some(clip) = arrived {
            self.leave();
            self.now = Some(Voice {
                id: clip.id,
                pcm: clip.pcm,
                at: 0,
                gain: 0.0,
            });
        }
        let wanted = self.shared.wanted.load(Relaxed);
        if self.now.as_ref().is_some_and(|voice| voice.id != wanted) {
            self.leave();
        }
        let paused = self.shared.paused.load(Relaxed);
        let loudness = if self.shared.hush.load(Relaxed) {
            0.0
        } else {
            1.0
        };
        let (up, down) = (self.up, self.down);
        let mut peak = 0.0f32;
        for frame in dest.chunks_mut(channels) {
            let mut sample = 0.0f32;
            if let Some(voice) = &mut self.now {
                if paused {
                    voice.gain = (voice.gain - down).max(0.0);
                } else {
                    voice.gain = (voice.gain + up).min(1.0);
                }
                // A paused clip keeps its place once it has gone quiet.
                if voice.gain > 0.0 {
                    if let Some(value) = voice.pcm.get(voice.at) {
                        sample += value * voice.gain;
                        voice.at += 1;
                    }
                }
            }
            for voice in &mut self.leaving {
                voice.gain = (voice.gain - down).max(0.0);
                match voice.pcm.get(voice.at) {
                    Some(value) => {
                        sample += value * voice.gain;
                        voice.at += 1;
                    }
                    None => voice.gain = 0.0,
                }
            }
            peak = peak.max(sample.abs());
            frame.fill(T::from_sample(sample * loudness));
        }
        self.leaving.retain(|voice| voice.gain > 0.0);
        if let Some(voice) = &self.now {
            let length = voice.pcm.len().max(1);
            self.shared
                .position
                .store(voice.at.min(length) * 65536 / length, Relaxed);
            if voice.at >= voice.pcm.len() {
                self.shared.ended.store(voice.id, Relaxed);
                self.now = None;
            }
        }
        self.shared.level.store((peak * 1000.0) as usize, Relaxed);
    }

    /// What is sounding goes out with a fade.
    fn leave(&mut self) {
        if let Some(voice) = self.now.take() {
            if voice.gain > 0.0 {
                if self.leaving.len() == self.leaving.capacity() {
                    self.leaving.remove(0);
                }
                self.leaving.push(voice);
            }
        }
    }
}

struct Line {
    stream: cpal::Stream,
    stretch: Stretch,
    rate: u32,
    channels: u16,
    format: cpal::SampleFormat,
    /// Whether the device took the amount of ready sound that was asked for.
    ready_as_asked: bool,
}

fn build<T: cpal::SizedSample + cpal::FromSample<f32>>(
    device: &cpal::Device,
    config: &cpal::StreamConfig,
    mut mixer: Mixer,
) -> Result<cpal::Stream, String> {
    let channels = config.channels as usize;
    let shared = mixer.shared.clone();
    device
        .build_output_stream(
            config,
            move |data: &mut [T], _| mixer.render(data, channels),
            move |_| shared.broken.store(true, Relaxed),
            None,
        )
        .map_err(|e| e.to_string())
}

fn open(shared: &Arc<Shared>) -> Result<Line, String> {
    let device = cpal::default_host()
        .default_output_device()
        .ok_or("No audio output")?;
    let selected = device.default_output_config().map_err(|e| e.to_string())?;
    let format = selected.sample_format();
    let mut config = selected.config();
    let rate = config.sample_rate.0;
    let mut problem = String::new();
    for (asked, size) in [
        (true, cpal::BufferSize::Fixed(rate * READY_MS / 1000)),
        (false, cpal::BufferSize::Default),
    ] {
        config.buffer_size = size;
        let mixer = Mixer::new(shared.clone(), rate);
        let made = match format {
            cpal::SampleFormat::F32 => build::<f32>(&device, &config, mixer),
            cpal::SampleFormat::I16 => build::<i16>(&device, &config, mixer),
            cpal::SampleFormat::U16 => build::<u16>(&device, &config, mixer),
            cpal::SampleFormat::I32 => build::<i32>(&device, &config, mixer),
            _ => return Err("Unsupported audio device format".into()),
        };
        match made.and_then(|stream| stream.play().map(|_| stream).map_err(|e| e.to_string())) {
            Ok(stream) => {
                return Ok(Line {
                    stream,
                    stretch: Stretch::new(RECORDED, rate),
                    rate,
                    channels: config.channels,
                    format,
                    ready_as_asked: asked,
                })
            }
            Err(error) => problem = error,
        }
    }
    Err(problem)
}

struct Order {
    id: u32,
    key: String,
}

/// The worker: owns the line, unpacks a clip and hands it to the device's thread.
fn work(orders: Receiver<Order>, shared: Arc<Shared>, opened: Option<Sender<String>>) {
    // A little above the ordinary: its work is short, and a line that is asked for
    // should not wait behind whatever else the computer is doing.
    os::priority(os::ABOVE_NORMAL);
    let mut line: Option<Line> = None;
    let mut kept: Vec<Arc<[f32]>> = Vec::new();
    let mut quiet_since = Instant::now();
    // Since when the line rests: open, and not running.
    let mut resting: Option<Instant> = None;
    loop {
        match orders.recv_timeout(Duration::from_millis(200)) {
            Ok(mut order) => {
                // Only the last of several orders matters.
                while let Ok(newer) = orders.try_recv() {
                    order = newer;
                }
                if shared.wanted.load(Relaxed) != order.id {
                    continue;
                }
                if shared.broken.swap(false, Relaxed) {
                    line = None;
                }
                if let Some(since) = resting.take() {
                    let woke = since.elapsed() < CLOSE_AFTER
                        && line.as_ref().is_some_and(|line| line.stream.play().is_ok());
                    if !woke {
                        line = None;
                    }
                }
                let mut device = String::new();
                if line.is_none() {
                    let began = Instant::now();
                    match open(&shared) {
                        Ok(made) => {
                            device = format!(
                                "The sound device runs at {} Hz with {} channels, as {:?}. {} ms of sound kept ready: {}. Opening it took {} ms.",
                                made.rate,
                                made.channels,
                                made.format,
                                READY_MS,
                                if made.ready_as_asked {
                                    "taken as asked"
                                } else {
                                    "refused, the device's own amount is used"
                                },
                                began.elapsed().as_millis()
                            );
                            line = Some(made);
                        }
                        Err(error) => {
                            eprintln!("Lia audio: {error}");
                            if let Some(tell) = &opened {
                                let _ = tell.send(format!("No line: {error}"));
                            }
                            shared.failed.store(true, Relaxed);
                            shared.ended.store(order.id, Relaxed);
                            continue;
                        }
                    }
                }
                let stretch = &line.as_ref().unwrap().stretch;
                let began = Instant::now();
                match decode(&order.key) {
                    Ok(pcm) => {
                        let unpacked = began.elapsed().as_millis();
                        let pcm: Arc<[f32]> = stretch.run(&pcm).into();
                        kept.push(pcm.clone());
                        *shared.next.lock().unwrap() = Some(Clip { id: order.id, pcm });
                        quiet_since = Instant::now();
                        if let Some(tell) = &opened {
                            let _ = tell.send(format!(
                                "{device} Unpacking the clip took {unpacked} ms and bringing it to the device's rate {} ms.",
                                began.elapsed().as_millis() - unpacked
                            ));
                        }
                    }
                    Err(error) => {
                        eprintln!("Lia audio: {error}");
                        shared.failed.store(true, Relaxed);
                        shared.ended.store(order.id, Relaxed);
                    }
                }
            }
            Err(RecvTimeoutError::Timeout) => {
                // A clip the device's thread has let go of is freed here.
                kept.retain(|clip| Arc::strong_count(clip) > 1);
                if shared.broken.swap(false, Relaxed) {
                    // Headphones pulled out, or the device was switched off.
                    line = None;
                    kept.clear();
                    shared.next.lock().unwrap().take();
                    shared.failed.store(true, Relaxed);
                    shared.ended.store(shared.wanted.load(Relaxed), Relaxed);
                }
                let sounding = !kept.is_empty() && !shared.paused.load(Relaxed);
                if sounding {
                    quiet_since = Instant::now();
                    // She was paused for long and goes on now.
                    if resting.take().is_some() {
                        let woke = line.as_ref().is_some_and(|line| line.stream.play().is_ok());
                        if !woke {
                            shared.broken.store(true, Relaxed);
                        }
                    }
                } else if let Some(open) = &line {
                    match resting {
                        None if quiet_since.elapsed() > REST_AFTER => {
                            let _ = open.stream.pause();
                            resting = Some(Instant::now());
                        }
                        Some(since) if since.elapsed() > CLOSE_AFTER && kept.is_empty() => {
                            line = None;
                            resting = None;
                        }
                        _ => {}
                    }
                }
            }
            Err(RecvTimeoutError::Disconnected) => {
                // The program is closing. What is sounding gets its fade.
                shared.wanted.store(0, Relaxed);
                std::thread::sleep(Duration::from_millis(40));
                break;
            }
        }
    }
}

#[derive(Default)]
pub struct Player {
    shared: Arc<Shared>,
    orders: Option<Sender<Order>>,
    count: u32,
    pub key: String,
    /// A line that waits for the one that is sounding, and until when it is worth saying.
    waiting: Option<(String, Instant)>,
    /// Asks for nothing from a device. For tests of who speaks when.
    #[cfg(test)]
    pretend: bool,
}
impl Player {
    pub fn failed(&self) -> bool {
        self.shared.failed.load(Relaxed)
    }
    pub fn active(&self) -> bool {
        let wanted = self.shared.wanted.load(Relaxed);
        wanted != 0 && self.shared.ended.load(Relaxed) != wanted
    }
    pub fn paused(&self) -> bool {
        self.active() && self.shared.paused.load(Relaxed)
    }
    pub fn level(&self) -> usize {
        if self.active() && !self.paused() {
            self.shared.level.load(Relaxed)
        } else {
            0
        }
    }
    /// How far the clip has played, from nought to one.
    pub fn position(&self) -> f32 {
        if self.active() {
            self.shared.position.load(Relaxed) as f32 / 65536.0
        } else {
            0.0
        }
    }
    pub fn pause(&self) {
        if self.active() {
            self.shared.paused.fetch_xor(true, Relaxed);
        }
    }
    pub fn stop(&mut self) {
        self.waiting = None;
        self.shared.wanted.store(0, Relaxed);
        self.shared.paused.store(false, Relaxed);
        self.key.clear();
    }
    /// Says a line now. What was sounding fades out for it.
    pub fn play(&mut self, key: &str) {
        self.waiting = None;
        self.count = self.count.wrapping_add(1).max(1);
        self.key = key.to_string();
        self.shared.paused.store(false, Relaxed);
        self.shared.failed.store(false, Relaxed);
        self.shared.position.store(0, Relaxed);
        self.shared.level.store(0, Relaxed);
        self.shared.wanted.store(self.count, Relaxed);
        #[cfg(test)]
        if self.pretend {
            return;
        }
        let order = Order {
            id: self.count,
            key: self.key.clone(),
        };
        if self.orders.is_none() {
            let (send, receive) = channel();
            let shared = self.shared.clone();
            let started = std::thread::Builder::new()
                .name("lia-voice".into())
                .spawn(move || work(receive, shared, None));
            if started.is_ok() {
                self.orders = Some(send);
            }
        }
        let sent = self
            .orders
            .as_ref()
            .is_some_and(|orders| orders.send(order).is_ok());
        if !sent {
            self.orders = None;
            self.shared.failed.store(true, Relaxed);
            self.shared.ended.store(self.count, Relaxed);
        }
    }
    /// Says a line after the one that is sounding, when that one ends within `patience`
    /// seconds. Otherwise the line is not said at all: late praise is worse than none.
    pub fn play_after(&mut self, key: &str, patience: f32) {
        if self.active() && !self.paused() {
            let until = Instant::now() + Duration::from_secs_f32(patience);
            self.waiting = Some((key.to_string(), until));
        } else {
            self.play(key);
        }
    }
    /// Whether a line is waiting its turn.
    #[cfg(test)]
    pub fn waiting(&self) -> bool {
        self.waiting.is_some()
    }
    /// To be called every frame: gives a waiting line its turn.
    pub fn tick(&mut self) {
        let Some((key, until)) = self.waiting.clone() else {
            return;
        };
        if !self.active() {
            self.play(&key);
        } else if Instant::now() > until {
            self.waiting = None;
        }
    }
}
impl Drop for Player {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Opens the line as the program does and plays one recording through it at no loudness,
/// while the processor is kept busy. Says what the device gave and how evenly the buffer
/// was asked for. `lifted` false leaves the thread at the priority the audio library gets,
/// to compare. The busy threads run below the ordinary priority, as a build does, or at
/// the ordinary one when `hard`.
pub fn check_line(key: &str, busy_threads: usize, lifted: bool, hard: bool) -> Result<String, String> {
    let shared = Arc::<Shared>::default();
    shared.hush.store(true, Relaxed);
    os::LIFT.store(lifted, Relaxed);
    let seconds = bank()
        .0
        .get(key)
        .map(|entry| entry.2 as f32 / RECORDED as f32)
        .ok_or("Missing voice clip")?;
    let (send, receive) = channel();
    let (tell, told) = channel();
    let worker = {
        let shared = shared.clone();
        std::thread::spawn(move || work(receive, shared, Some(tell)))
    };
    let stop = Arc::new(AtomicBool::new(false));
    let busy: Vec<_> = (0..busy_threads)
        .map(|_| {
            let stop = stop.clone();
            std::thread::spawn(move || {
                if !hard {
                    os::priority(os::BELOW_NORMAL);
                }
                let mut x = 1u64;
                while !stop.load(Relaxed) {
                    x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                    std::hint::black_box(x);
                }
            })
        })
        .collect();
    let began = Instant::now();
    shared.wanted.store(1, Relaxed);
    send.send(Order {
        id: 1,
        key: key.to_string(),
    })
    .map_err(|e| e.to_string())?;
    let device = told.recv_timeout(Duration::from_secs(30));
    if device.is_err() {
        stop.store(true, Relaxed);
    }
    let device = device.map_err(|_| "The line did not open in thirty seconds".to_string())?;
    let mut finished = false;
    while began.elapsed().as_secs_f32() < seconds + 36.0 {
        if shared.ended.load(Relaxed) == 1 {
            finished = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    let took = began.elapsed().as_secs_f32();
    stop.store(true, Relaxed);
    for thread in busy {
        let _ = thread.join();
    }
    drop(send);
    let _ = worker.join();
    if shared.failed.load(Relaxed) {
        return Err(device);
    }
    let report = format!(
        "{device}\nThe thread that fills it: priority {} ({}), in the Pro Audio class: {}.\n\
         Played {key} ({seconds:.2} s) at no loudness with {busy_threads} busy threads beside it ({}): {} in {took:.2} s. \
         {} requests, the largest for {} frames, the longest wait between two {:.1} ms.",
        shared.priority.load(Relaxed),
        if lifted { "asked for here" } else { "left as the audio library gets it" },
        if shared.pro_audio.load(Relaxed) { "yes" } else { "no" },
        if hard { "at ordinary priority" } else { "below ordinary priority, as a build runs" },
        if finished { "it reached its end" } else { "it did NOT reach its end" },
        shared.calls.load(Relaxed),
        shared.largest_request.load(Relaxed),
        shared.longest_wait_us.load(Relaxed) as f32 / 1000.0,
    );
    if finished {
        Ok(report)
    } else {
        Err(report)
    }
}

#[cfg(windows)]
mod os {
    use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
    /// Whether the thread asks for its priority. Only the check of the line turns it off.
    pub static LIFT: AtomicBool = AtomicBool::new(true);

    #[link(name = "kernel32")]
    extern "system" {
        fn GetCurrentThread() -> isize;
        fn SetThreadPriority(thread: isize, priority: i32) -> i32;
        fn GetThreadPriority(thread: isize) -> i32;
    }
    #[link(name = "avrt", kind = "raw-dylib")]
    extern "system" {
        fn AvSetMmThreadCharacteristicsW(task: *const u16, index: *mut u32) -> isize;
    }
    pub const ABOVE_NORMAL: i32 = 1;
    pub const BELOW_NORMAL: i32 = -1;
    /// Sets the priority of the thread this is called on.
    pub fn priority(level: i32) {
        // SAFETY: acts on the calling thread through its own pseudo handle.
        unsafe {
            SetThreadPriority(GetCurrentThread(), level);
        }
    }
    /// "Pro Audio" and its end, as Windows wants its text.
    const TASK: [u16; 10] = [80, 114, 111, 32, 65, 117, 100, 105, 111, 0];
    const TIME_CRITICAL: i32 = 15;

    /// Asks for the priority sound needs, for the thread this is called on. Gives the
    /// priority the thread then has and whether Windows took it into its class for audio.
    pub fn lift() -> (i32, bool) {
        // SAFETY: both calls act on the calling thread through its own pseudo handle,
        // and the text handed over is a constant that ends in a nought.
        unsafe {
            let me = GetCurrentThread();
            if !LIFT.load(Relaxed) {
                return (GetThreadPriority(me), false);
            }
            SetThreadPriority(me, TIME_CRITICAL);
            let priority = GetThreadPriority(me);
            let mut index = 0u32;
            let class = AvSetMmThreadCharacteristicsW(TASK.as_ptr(), &mut index);
            (priority, class != 0)
        }
    }
}
#[cfg(not(windows))]
mod os {
    use std::sync::atomic::AtomicBool;
    pub static LIFT: AtomicBool = AtomicBool::new(true);
    pub const ABOVE_NORMAL: i32 = 1;
    pub const BELOW_NORMAL: i32 = -1;
    pub fn priority(_level: i32) {}
    pub fn lift() -> (i32, bool) {
        (0, false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_lesson_step_has_the_right_caption() {
        for l in liyab_core::lessons::all() {
            for (i, s) in l.steps.iter().enumerate() {
                assert_eq!(
                    words(&format!("{}/{i}", l.id)),
                    Some(s.say.as_str()),
                    "{} step {i}: make the recordings again with tools/make_lia.py",
                    l.id
                );
            }
        }
    }

    /// Cargo goes by the date of a file. A bank that had been copied with its old date was not built in, and for a night
    /// the program carried the recordings of the day before (found on 1 January 2027).
    #[test]
    fn the_bank_in_the_program_is_the_one_in_the_folder() {
        use std::io::Read;
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/lia.bank");
        let Ok(mut file) = std::fs::File::open(path) else {
            return;
        };
        let do_this = "another bank than assets/lia.bank was built in: give that file a new date, and build again";
        assert_eq!(file.metadata().unwrap().len(), built_in().len() as u64, "{do_this}");
        // The list at the front has every recording with its words, its place and its length.
        let mut size = [0; 4];
        file.read_exact(&mut size).unwrap();
        let mut list = vec![0; u32::from_le_bytes(size) as usize];
        file.read_exact(&mut list).unwrap();
        assert!(built_in()[4..4 + list.len()] == list[..], "{do_this}");
    }

    #[test]
    fn all_voice_clips_decode_and_have_a_signal() {
        // In a Liyab built without the bank there is nothing to decode: the test of the
        // written words below then holds what she says. Four threads share the recordings:
        // one alone took half an hour in a build for tests.
        let clips: Vec<(&String, usize)> = bank().0.iter().map(|(key, entry)| (key, entry.2)).collect();
        std::thread::scope(|scope| {
            for part in clips.chunks(clips.len().div_ceil(4).max(1)) {
                scope.spawn(move || {
                    for (key, samples) in part {
                        let pcm = decode(key).unwrap();
                        assert!(pcm.len().abs_diff(*samples) < 2048, "{key} {} vs {samples}", pcm.len());
                        let loudest = pcm.iter().fold(0.0f32, |loudest, sample| loudest.max(sample.abs()));
                        assert!(loudest > 0.036 && loudest <= 1.0, "{key}: {loudest}");
                    }
                });
            }
        });
    }

    #[test]
    fn the_written_words_are_the_words_of_the_bank() {
        assert!(written().len() >= 30, "only {} short lines are written down", written().len());
        assert!(written().contains_key("hello") && written().contains_key("bye1"));
        let (index, _) = bank();
        if index.is_empty() {
            return;
        }
        // With the bank there, the two must say the same: a line that is recorded anew
        // is written down anew.
        let short: Vec<(&String, &Entry)> = index.iter().filter(|(key, _)| !key.contains('/')).collect();
        assert_eq!(short.len(), written().len());
        for (key, entry) in short {
            assert_eq!(written().get(key), Some(&entry.3), "{key}");
        }
    }

    #[test]
    fn every_short_line_has_several_ways_to_be_said() {
        for prefix in ["check", "ok", "tip", "up", "sent", "oops", "lost", "finish", "bye"] {
            assert!(variants(prefix) >= 3, "{prefix} has {}", variants(prefix));
        }
        assert!(words("hello").is_some() && words("hello2").is_some());
    }

    fn mixer(rate: u32) -> (Arc<Shared>, Mixer) {
        let shared = Arc::<Shared>::default();
        os::LIFT.store(false, Relaxed);
        (shared.clone(), Mixer::new(shared, rate))
    }
    fn give(shared: &Shared, id: u32, pcm: Vec<f32>) {
        shared.wanted.store(id, Relaxed);
        *shared.next.lock().unwrap() = Some(Clip {
            id,
            pcm: pcm.into(),
        });
    }
    fn largest_step(samples: &[f32]) -> f32 {
        samples
            .windows(2)
            .map(|pair| (pair[1] - pair[0]).abs())
            .fold(0.0, f32::max)
    }

    #[test]
    fn the_same_sound_goes_to_every_channel_and_a_pause_keeps_her_place() {
        let (shared, mut mixer) = mixer(48_000);
        give(&shared, 1, (0..48_000).map(|n| (n % 100) as f32 / 100.0).collect());
        let mut out = [0.0f32; 2000];
        mixer.render(&mut out, 2);
        assert!(out.chunks(2).all(|frame| frame[0] == frame[1]));
        assert!(out[1998] > 0.0);
        // A pause goes quiet over a few milliseconds, then stays where it was.
        shared.paused.store(true, Relaxed);
        let mut quiet = [0.0f32; 4000];
        mixer.render(&mut quiet, 2);
        let place = shared.position.load(Relaxed);
        mixer.render(&mut quiet, 2);
        assert_eq!(quiet, [0.0; 4000]);
        assert_eq!(shared.position.load(Relaxed), place);
        assert_eq!(shared.ended.load(Relaxed), 0);
        shared.paused.store(false, Relaxed);
        mixer.render(&mut out, 2);
        assert!(out[1998] > 0.0 && shared.position.load(Relaxed) > place);
    }

    #[test]
    fn nothing_begins_or_ends_with_a_step() {
        // A steady full level is the hardest thing to start and to stop without a click.
        let rate = 48_000;
        let (shared, mut mixer) = mixer(rate);
        let limit = 1.0 / (FADE_IN * rate as f32) + 1.0 / (FADE_OUT * rate as f32) + 1e-4;
        give(&shared, 1, vec![1.0; rate as usize]);
        let mut heard = Vec::new();
        let mut block = [0.0f32; 480];
        for _ in 0..10 {
            mixer.render(&mut block, 1);
            heard.extend_from_slice(&block);
        }
        assert!(heard[0] < 0.01 && heard[4799] > 0.99);
        // Another line takes over: the first fades out under the second.
        give(&shared, 2, vec![-1.0; rate as usize]);
        for _ in 0..10 {
            mixer.render(&mut block, 1);
            heard.extend_from_slice(&block);
        }
        assert!(heard[9599] < -0.99);
        // A pause, and on again.
        shared.paused.store(true, Relaxed);
        for _ in 0..5 {
            mixer.render(&mut block, 1);
            heard.extend_from_slice(&block);
        }
        assert_eq!(heard[heard.len() - 1], 0.0);
        shared.paused.store(false, Relaxed);
        for _ in 0..5 {
            mixer.render(&mut block, 1);
            heard.extend_from_slice(&block);
        }
        // And she is told to stop.
        shared.wanted.store(0, Relaxed);
        for _ in 0..5 {
            mixer.render(&mut block, 1);
            heard.extend_from_slice(&block);
        }
        assert_eq!(heard[heard.len() - 1], 0.0);
        assert!(largest_step(&heard) <= limit, "{} > {limit}", largest_step(&heard));
        assert!(mixer.now.is_none() && mixer.leaving.is_empty());
    }

    #[test]
    fn a_clip_that_plays_out_is_marked_ended_and_let_go() {
        let (shared, mut mixer) = mixer(24_000);
        let pcm: Arc<[f32]> = vec![0.5f32; 1000].into();
        shared.wanted.store(7, Relaxed);
        *shared.next.lock().unwrap() = Some(Clip {
            id: 7,
            pcm: pcm.clone(),
        });
        let mut block = [0.0f32; 600];
        mixer.render(&mut block, 1);
        assert_eq!(shared.ended.load(Relaxed), 0);
        assert!(shared.position.load(Relaxed) > 30_000);
        mixer.render(&mut block, 1);
        assert_eq!(shared.ended.load(Relaxed), 7);
        assert_eq!(block[599], 0.0);
        // The worker holds the only copy now, and frees it on its own thread.
        assert_eq!(Arc::strong_count(&pcm), 1);
    }

    /// How strong one frequency is in a signal.
    fn strength(samples: &[f32], rate: f64, hz: f64) -> f64 {
        let (mut re, mut im) = (0.0f64, 0.0f64);
        for (n, &s) in samples.iter().enumerate() {
            let angle = 2.0 * std::f64::consts::PI * hz * n as f64 / rate;
            re += s as f64 * angle.cos();
            im += s as f64 * angle.sin();
        }
        2.0 * (re * re + im * im).sqrt() / samples.len() as f64
    }

    #[test]
    fn stretching_keeps_a_tone_and_adds_nothing_above_it() {
        let tone = |hz: f64| -> Vec<f32> {
            (0..12_000)
                .map(|n| (2.0 * std::f64::consts::PI * hz * n as f64 / 24_000.0).sin() as f32)
                .collect()
        };
        for to in [48_000u32, 44_100, 96_000, 32_000, 16_000] {
            let stretch = Stretch::new(24_000, to);
            let low = stretch.run(&tone(1_000.0));
            assert_eq!(low.len(), 12_000 * to as usize / 24_000);
            let middle = &low[low.len() / 4..low.len() * 3 / 4];
            let kept = strength(middle, to as f64, 1_000.0);
            assert!((kept - 1.0).abs() < 0.01, "{to}: a 1 kHz tone came out at {kept}");
            // A high tone must not come back as a second tone above the recording's
            // range. Straight lines between samples leave it there at a third (-10 dB).
            if to >= 44_100 {
                let high = stretch.run(&tone(9_000.0));
                let middle = &high[high.len() / 4..high.len() * 3 / 4];
                let wanted = strength(middle, to as f64, 9_000.0);
                let mirror = strength(middle, to as f64, 15_000.0);
                assert!(wanted > 0.95, "{to}: 9 kHz came out at {wanted}");
                assert!(mirror < 0.003, "{to}: a mirror tone at {mirror}");
            }
        }
        // The old way, for the record of what was wrong.
        let lines = Stretch {
            up: 2,
            down: 1,
            taps: 0,
            table: Vec::new(),
        };
        let high = lines.run(&tone(9_000.0));
        assert!(strength(&high[6_000..18_000], 48_000.0, 15_000.0) > 0.1);
    }

    #[test]
    fn a_reaction_waits_for_a_sentence_that_is_ending_and_is_dropped_when_it_is_late() {
        let mut player = Player::default();
        player.pretend = true;
        player.play("a-button/0");
        assert!(player.active() && player.key == "a-button/0");
        player.play_after("ok1", 0.05);
        assert!(player.waiting() && player.key == "a-button/0");
        // The sentence ends in time: the reaction is said.
        player.shared.ended.store(player.count, Relaxed);
        player.tick();
        assert!(player.active() && player.key == "ok1" && !player.waiting());
        // The next one waits too long behind a long sentence and is given up.
        player.play("a-button/1");
        player.play_after("ok2", 0.0);
        std::thread::sleep(Duration::from_millis(5));
        player.tick();
        assert!(!player.waiting() && player.key == "a-button/1" && player.active());
        // With nothing sounding, or with her paused, a line is said at once.
        player.stop();
        player.play_after("ok3", 1.0);
        assert!(player.key == "ok3" && !player.waiting());
        player.pause();
        assert!(player.paused());
        player.play_after("ok1", 1.0);
        assert!(player.key == "ok1" && !player.paused());
    }
}
