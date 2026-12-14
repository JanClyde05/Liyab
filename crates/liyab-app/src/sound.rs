//! Sounds that are no speech: the keys, the bolt and the notes of the opening and the
//! closing.
//!
//! None of them is a recording. Each is made by arithmetic when it is first wanted: a
//! sine that falls, noise through a filter that opens, a handful of notes. They are made
//! at the rate of the sound device, kept, and mixed by a small player of their own, so
//! that Lia's voice and its player stay exactly as they are.
//!
//! Whoever wrote this could not hear them. What is tested is what can be tested without
//! ears: that each begins and ends in silence, never passes full scale, is as long as it
//! is meant to be, and has its strength at the pitches it is meant to have.
//! `liyab --sounds FOLDER` writes each of them, and the whole of the opening and of the
//! closing, as sound files to listen to.

use std::collections::HashMap;
use std::f32::consts::{PI, TAU};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};

/// One of the sounds, by what happens when it is heard.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Sound {
    /// A key of her laptop. There are four, a little apart in pitch.
    Key(u8),
    /// She waves: one small note that rises.
    Wave,
    /// The editor opens out of her laptop: air, rising.
    Open,
    /// The editor closes down to the tile: air, falling.
    Close,
    /// She has the idea: a note that climbs.
    Idea,
    /// The compiler says yes: two notes, the second higher.
    Verified,
    /// The bolt from her hand: a pitch that falls fast, and crackles.
    Bolt,
    /// The mark is whole: a low thud with a bright edge.
    Whole,
    /// The light of the mark goes on.
    LightOn,
    /// The light of the mark goes off.
    LightOff,
    /// The name: five notes one after another, left to ring.
    Name,
    /// Her nod: one high note.
    Nod,
    /// The mark flies to its place at the top of the window.
    Away,
    /// The closing: three notes, going down.
    Goodbye,
    /// The last light goes out.
    Out,
}

/// Every sound there is, for what makes or checks all of them.
pub const ALL: [Sound; 18] = [
    Sound::Key(0),
    Sound::Key(1),
    Sound::Key(2),
    Sound::Key(3),
    Sound::Wave,
    Sound::Open,
    Sound::Close,
    Sound::Idea,
    Sound::Verified,
    Sound::Bolt,
    Sound::Whole,
    Sound::LightOn,
    Sound::LightOff,
    Sound::Name,
    Sound::Nod,
    Sound::Away,
    Sound::Goodbye,
    Sound::Out,
];

impl Sound {
    /// The name of its file, when it is written out to be listened to.
    pub fn file(self) -> String {
        match self {
            Sound::Key(which) => format!("key-{}", which % 4 + 1),
            Sound::Wave => "wave".into(),
            Sound::Open => "open".into(),
            Sound::Close => "close".into(),
            Sound::Idea => "idea".into(),
            Sound::Verified => "verified".into(),
            Sound::Bolt => "bolt".into(),
            Sound::Whole => "whole".into(),
            Sound::LightOn => "light-on".into(),
            Sound::LightOff => "light-off".into(),
            Sound::Name => "name".into(),
            Sound::Nod => "nod".into(),
            Sound::Away => "away".into(),
            Sound::Goodbye => "goodbye".into(),
            Sound::Out => "out".into(),
        }
    }

    /// How loud its loudest moment is, where one is all a device can give. The quiet ones
    /// are the ones that come often.
    fn peak(self) -> f32 {
        match self {
            Sound::Key(_) => 0.30,
            Sound::LightOn | Sound::LightOff => 0.28,
            Sound::Wave | Sound::Nod | Sound::Idea => 0.34,
            Sound::Open | Sound::Close | Sound::Away => 0.36,
            Sound::Verified | Sound::Out => 0.42,
            Sound::Name | Sound::Goodbye => 0.46,
            Sound::Bolt => 0.55,
            Sound::Whole => 0.62,
        }
    }
}

/// Numbers with no pattern in them, the same every time: a sound is the same sound
/// whenever it is made.
struct Noise(u32);
impl Noise {
    fn new(seed: u32) -> Self {
        Noise(seed.wrapping_mul(2_654_435_761).max(1))
    }
    /// From minus one to one.
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / 8_388_608.0 - 1.0
    }
}

/// Lets through what is near one pitch, which may move while it runs. It is the state
/// variable filter, which stays steady while the pitch is under a sixth of the rate.
#[derive(Default)]
struct Band {
    low: f32,
    band: f32,
}
impl Band {
    fn run(&mut self, input: f32, hz: f32, damping: f32, rate: f32) -> f32 {
        let turn = 2.0 * (PI * hz.min(rate / 7.0) / rate).sin();
        self.low += turn * self.band;
        let high = input - self.low - damping * self.band;
        self.band += turn * high;
        self.band
    }
}

/// A pitch that glides from one to another, by the same step of pitch in each moment.
fn glide(from: f32, to: f32, share: f32) -> f32 {
    from * (to / from).powf(share.clamp(0.0, 1.0))
}

/// A struck note: it is there at once, and dies away by a third in each `ring` seconds.
fn struck(since: f32, ring: f32) -> f32 {
    if since < 0.0 {
        0.0
    } else {
        (since / 0.005).min(1.0) * (-since / ring).exp()
    }
}

/// Fills so many seconds with what `at` gives for each moment. It is told the moment
/// and the time from one sample to the next.
fn fill(seconds: f32, rate: u32, mut at: impl FnMut(f32, f32) -> f32) -> Vec<f32> {
    let step = 1.0 / rate as f32;
    let count = (seconds * rate as f32) as usize;
    (0..count).map(|index| at(index as f32 * step, step)).collect()
}

/// Makes a sound as numbers from minus one to one, so many a second.
pub fn make(sound: Sound, rate: u32) -> Vec<f32> {
    let per_second = rate as f32;
    let mut out = match sound {
        Sound::Key(which) => {
            let pitch = [1650.0, 1480.0, 1820.0, 1560.0][usize::from(which % 4)];
            let mut noise = Noise::new(11 + u32::from(which % 4));
            let mut before = 0.0;
            fill(0.075, rate, |t, _| {
                // The edge of a key is noise with its low part taken away.
                let white = noise.next();
                let edge = (white - before) * 0.5 * (-t / 0.0025).exp();
                before = white;
                let cap = (TAU * pitch * t).sin() * (-t / 0.011).exp() * 0.5;
                let bed = (TAU * 190.0 * t).sin() * (-t / 0.022).exp() * 0.8;
                edge + cap + bed
            })
        }
        Sound::Wave => {
            let mut phase = 0.0f32;
            fill(0.16, rate, |t, step| {
                phase += TAU * glide(520.0, 1040.0, t / 0.09) * step;
                (phase.sin() + 0.18 * (2.0 * phase).sin()) * struck(t, 0.05)
            })
        }
        Sound::Open | Sound::Close | Sound::Away => {
            let (seconds, from, to) = match sound {
                Sound::Open => (0.46, 300.0, 3400.0),
                Sound::Close => (0.42, 3000.0, 260.0),
                _ => (0.40, 500.0, 4200.0),
            };
            let mut noise = Noise::new(31);
            let mut air = Band::default();
            let mut phase = 0.0f32;
            fill(seconds, rate, |t, step| {
                let share = t / seconds;
                let centre = glide(from, to, share);
                // It swells and goes, as a thing passing does.
                let swell = (PI * share).sin().powf(1.6);
                phase += TAU * centre * 0.5 * step;
                (air.run(noise.next(), centre, 0.55, per_second) + 0.1 * phase.sin()) * swell
            })
        }
        Sound::Idea => {
            let mut phase = 0.0f32;
            fill(0.42, rate, |t, step| {
                let share = t / 0.42;
                phase += TAU * glide(620.0, 1240.0, share * share) * step;
                let shimmer = 1.0 + 0.2 * (TAU * 18.0 * t).sin();
                let swell = (t / 0.03).min(1.0) * ((0.42 - t) / 0.09).clamp(0.0, 1.0);
                (phase.sin() + 0.4 * (1.5 * phase).sin()) * shimmer * swell
            })
        }
        Sound::Verified => fill(0.6, rate, |t, _| {
            [(0.0, 987.77), (0.085, 1318.51)]
                .iter()
                .map(|(at, pitch)| {
                    let since = t - at;
                    let turn = TAU * pitch * since;
                    (turn.sin() + 0.3 * (2.0 * turn).sin() + 0.1 * (3.0 * turn).sin())
                        * struck(since, 0.17)
                })
                .sum::<f32>()
        }),
        Sound::Bolt => {
            let mut noise = Noise::new(53);
            let mut hiss = Band::default();
            let mut phase = 0.0f32;
            let mut held = 1.0f32;
            let mut held_until = 0.0f32;
            fill(0.58, rate, |t, step| {
                phase += TAU * (150.0 + 2600.0 * (-t / 0.085).exp()) * step;
                // It crackles: its strength is thrown anew a hundred and ten times a second.
                if t >= held_until {
                    held = 0.35 + 0.65 * (noise.next() * 0.5 + 0.5);
                    held_until = t + 1.0 / 110.0;
                }
                let buzz = phase.sin()
                    + 0.5 * (2.0 * phase).sin()
                    + 0.33 * (3.0 * phase).sin()
                    + 0.25 * (4.0 * phase).sin();
                let spit = hiss.run(noise.next(), 3800.0, 0.5, per_second) * (-t / 0.10).exp();
                let thump = ((TAU * 110.0 * t).sin() + 0.4 * (TAU * 220.0 * t).sin()) * (-t / 0.05).exp();
                let whole = (t / 0.003).min(1.0) * (-t / 0.17).exp();
                (buzz * 0.32 * held + spit * 0.6) * whole + thump * 0.4
            })
        }
        Sound::Whole => {
            let mut noise = Noise::new(71);
            let mut before = 0.0;
            let mut phase = 0.0f32;
            fill(0.75, rate, |t, step| {
                // A laptop's speakers give little under 150 Hz. The thud rests at 82 Hz,
                // and has its double and its triple in it, which such speakers do give:
                // the ear then hears the low note that is not there.
                phase += TAU * (82.0 + 120.0 * (-t / 0.04).exp()) * step;
                let low = phase.sin() + 0.45 * (2.0 * phase).sin() + 0.2 * (3.0 * phase).sin();
                let thud = low * (t / 0.002).min(1.0) * (-t / 0.19).exp();
                let white = noise.next();
                let edge = (white - before) * 0.5 * (-t / 0.004).exp();
                before = white;
                let ring = ((TAU * 1318.51 * t).sin() + 0.5 * (TAU * 1975.53 * t).sin())
                    * (-t / 0.25).exp();
                thud * 0.85 + edge * 0.5 + ring * 0.07
            })
        }
        Sound::LightOn | Sound::LightOff => {
            let pitch = if sound == Sound::LightOn { 1567.98 } else { 1174.66 };
            fill(0.13, rate, |t, _| {
                (TAU * pitch * t).sin() * struck(t, 0.03)
                    + 0.25 * (TAU * 2.0 * pitch * t).sin() * struck(t, 0.015)
            })
        }
        Sound::Name => fill(2.0, rate, |t, _| {
            let notes = [440.0, 554.37, 659.26, 880.0, 1108.73];
            let bells: f32 = notes
                .iter()
                .enumerate()
                .map(|(index, pitch)| {
                    let since = t - 0.075 * index as f32;
                    let turn = TAU * pitch * since;
                    // A bell has, beside its note, tones that are no whole multiple of
                    // it, and they die away sooner than the note does.
                    turn.sin() * struck(since, 0.6)
                        + 0.24 * (2.0 * turn).sin() * struck(since, 0.4)
                        + 0.16 * (2.76 * turn).sin() * struck(since, 0.22)
                        + 0.06 * (5.4 * turn).sin() * struck(since, 0.1)
                })
                .sum();
            // Under them a low note comes up slowly and stays a while.
            let under = (TAU * 220.0 * t).sin() * (t / 0.3).min(1.0) * (-t / 0.9).exp();
            bells + 0.3 * under
        }),
        Sound::Nod => fill(0.5, rate, |t, _| {
            (TAU * 1760.0 * t).sin() * struck(t, 0.16)
                + 0.25 * (TAU * 2640.0 * t).sin() * struck(t, 0.1)
        }),
        Sound::Goodbye => fill(1.4, rate, |t, _| {
            [659.26, 554.37, 440.0]
                .iter()
                .enumerate()
                .map(|(index, pitch)| {
                    let since = t - 0.11 * index as f32;
                    let turn = TAU * pitch * since;
                    (turn.sin() + 0.28 * (2.0 * turn).sin()) * struck(since, 0.5)
                })
                .sum::<f32>()
        }),
        Sound::Out => {
            let mut noise = Noise::new(97);
            let mut air = Band::default();
            let mut phase = 0.0f32;
            fill(0.55, rate, |t, step| {
                phase += TAU * glide(330.0, 110.0, t / 0.4) * step;
                let puff = air.run(noise.next(), 900.0, 0.8, per_second) * (-t / 0.06).exp();
                phase.sin() * struck(t, 0.2) + 0.3 * puff
            })
        }
    };
    settle(&mut out, rate, sound.peak());
    out
}

/// Brings a sound to its loudness, and has it begin and end in silence: a sound that
/// starts or stops at a height is heard as a click that is not part of it.
fn settle(out: &mut [f32], rate: u32, peak: f32) {
    let loudest = out.iter().fold(0.0f32, |most, value| most.max(value.abs()));
    if loudest > 0.0 {
        for value in out.iter_mut() {
            *value *= peak / loudest;
        }
    }
    let rise = (rate as usize / 1000).max(1);
    let fall = (rate as usize * 8 / 1000).max(1).min(out.len());
    let count = out.len();
    for (index, value) in out.iter_mut().enumerate() {
        let from_start = (index as f32 / rise as f32).min(1.0);
        let from_end = ((count - 1 - index) as f32 / fall as f32).min(1.0);
        *value *= from_start * from_end;
    }
}

/// Keeps what several sounds add up to within what a device can give, without the
/// harshness of cutting it off: below four fifths nothing is changed.
fn soft(sample: f32) -> f32 {
    let size = sample.abs();
    if size <= 0.8 {
        sample
    } else {
        sample.signum() * (0.8 + 0.2 * ((size - 0.8) / 0.2).tanh())
    }
}

/// When each sound of a scene comes: the moment in seconds, the sound, and how loud,
/// where one is as it was made.
pub type Cue = (f32, Sound, f32);

/// A whole scene as one sound, as it is heard when nothing is skipped.
pub fn mix(cues: &[Cue], seconds: f32, rate: u32) -> Vec<f32> {
    let mut out = vec![0.0f32; (seconds * rate as f32) as usize];
    let mut made: HashMap<Sound, Vec<f32>> = HashMap::new();
    for (at, sound, loudness) in cues {
        let pcm = made.entry(*sound).or_insert_with(|| make(*sound, rate));
        let from = (at * rate as f32) as usize;
        for (index, value) in pcm.iter().enumerate() {
            if let Some(slot) = out.get_mut(from + index) {
                *slot += value * loudness;
            }
        }
    }
    for value in &mut out {
        *value = soft(*value);
    }
    out
}

/// A sound as a file a player can open: one channel, sixteen bits.
pub fn wav(samples: &[f32], rate: u32) -> Vec<u8> {
    let bytes = samples.len() as u32 * 2;
    let mut file = Vec::with_capacity(44 + bytes as usize);
    file.extend_from_slice(b"RIFF");
    file.extend_from_slice(&(36 + bytes).to_le_bytes());
    file.extend_from_slice(b"WAVEfmt ");
    file.extend_from_slice(&16u32.to_le_bytes());
    file.extend_from_slice(&1u16.to_le_bytes());
    file.extend_from_slice(&1u16.to_le_bytes());
    file.extend_from_slice(&rate.to_le_bytes());
    file.extend_from_slice(&(rate * 2).to_le_bytes());
    file.extend_from_slice(&2u16.to_le_bytes());
    file.extend_from_slice(&16u16.to_le_bytes());
    file.extend_from_slice(b"data");
    file.extend_from_slice(&bytes.to_le_bytes());
    for sample in samples {
        let value = (sample.clamp(-1.0, 1.0) * 32767.0).round() as i16;
        file.extend_from_slice(&value.to_le_bytes());
    }
    file
}

// ---------------------------------------------------------------------------------------
// Playing them
// ---------------------------------------------------------------------------------------

/// How long the line stays open with nothing sounding, before it is given back.
const REST_AFTER: Duration = Duration::from_secs(12);
/// How many sounds may sound at once. More than that and the newest waits or is dropped.
const AT_ONCE: usize = 24;

/// A sound that is sounding, and how far it has got.
struct Playing {
    pcm: Arc<[f32]>,
    at: usize,
    loudness: f32,
}

/// What the player, its worker and the device's thread share.
#[derive(Default)]
struct Shared {
    /// Sounds the worker has handed over. The device's thread only tries the lock.
    next: Mutex<Vec<Playing>>,
    /// How many are sounding now.
    sounding: AtomicUsize,
    failed: AtomicBool,
    /// The device went away. The line is opened again for the next sound.
    broken: AtomicBool,
}

/// Fills the device's buffer. Nothing is made, waited for or freed here: a sound that is
/// over is let go of, and the worker, which holds it too, frees it.
struct Mixer {
    shared: Arc<Shared>,
    playing: Vec<Playing>,
}
impl Mixer {
    fn render<T: cpal::Sample + cpal::FromSample<f32>>(&mut self, dest: &mut [T], channels: usize) {
        if let Ok(mut next) = self.shared.next.try_lock() {
            while self.playing.len() < self.playing.capacity() {
                match next.pop() {
                    Some(sound) => self.playing.push(sound),
                    None => break,
                }
            }
        }
        for frame in dest.chunks_mut(channels.max(1)) {
            let mut sample = 0.0f32;
            for sound in &mut self.playing {
                if let Some(value) = sound.pcm.get(sound.at) {
                    sample += value * sound.loudness;
                    sound.at += 1;
                }
            }
            frame.fill(T::from_sample(soft(sample)));
        }
        self.playing.retain(|sound| sound.at < sound.pcm.len());
        self.shared.sounding.store(self.playing.len(), Relaxed);
    }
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
        .map_err(|error| error.to_string())
}

/// Opens the sound device. Gives the line and how many samples a second it takes.
fn open(shared: &Arc<Shared>) -> Result<(cpal::Stream, u32), String> {
    let device = cpal::default_host()
        .default_output_device()
        .ok_or("No audio output")?;
    let selected = device.default_output_config().map_err(|error| error.to_string())?;
    let config = selected.config();
    let mixer = Mixer {
        shared: shared.clone(),
        playing: Vec::with_capacity(AT_ONCE),
    };
    let stream = match selected.sample_format() {
        cpal::SampleFormat::F32 => build::<f32>(&device, &config, mixer),
        cpal::SampleFormat::I16 => build::<i16>(&device, &config, mixer),
        cpal::SampleFormat::U16 => build::<u16>(&device, &config, mixer),
        cpal::SampleFormat::I32 => build::<i32>(&device, &config, mixer),
        _ => return Err("Unsupported audio device format".into()),
    }?;
    stream.play().map_err(|error| error.to_string())?;
    Ok((stream, config.sample_rate.0))
}

enum Order {
    /// Open the line now, so that the first sound is not late.
    Warm,
    Play(Sound, f32),
}

/// The worker: owns the line, makes each sound once, and hands it to the device's thread.
fn work(orders: Receiver<Order>, shared: Arc<Shared>) {
    let mut line: Option<(cpal::Stream, u32)> = None;
    let mut made: HashMap<Sound, Arc<[f32]>> = HashMap::new();
    let mut used = Instant::now();
    loop {
        match orders.recv_timeout(Duration::from_millis(250)) {
            Ok(order) => {
                if shared.broken.swap(false, Relaxed) {
                    line = None;
                }
                if line.is_none() {
                    // A device at another rate wants the sounds made again.
                    made.clear();
                    match open(&shared) {
                        Ok(opened) => line = Some(opened),
                        Err(error) => {
                            eprintln!("Liyab sounds: {error}");
                            shared.failed.store(true, Relaxed);
                            continue;
                        }
                    }
                }
                used = Instant::now();
                let Order::Play(sound, loudness) = order else {
                    continue;
                };
                let rate = line.as_ref().map(|(_, rate)| *rate).unwrap_or(48_000);
                let pcm = made
                    .entry(sound)
                    .or_insert_with(|| make(sound, rate).into())
                    .clone();
                if let Ok(mut next) = shared.next.lock() {
                    if next.len() < AT_ONCE {
                        next.push(Playing { pcm, at: 0, loudness });
                    }
                }
            }
            Err(RecvTimeoutError::Timeout) => {
                let quiet = shared.sounding.load(Relaxed) == 0
                    && shared.next.lock().map(|next| next.is_empty()).unwrap_or(true);
                if line.is_some() && quiet && used.elapsed() > REST_AFTER {
                    // The line is given back. The next sound opens it again.
                    line = None;
                }
            }
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }
}

/// What the application plays its sounds through.
#[derive(Default)]
pub struct Effects {
    orders: Option<Sender<Order>>,
    shared: Arc<Shared>,
}
impl Effects {
    fn send(&mut self, order: Order) {
        if self.shared.failed.load(Relaxed) {
            return;
        }
        if self.orders.is_none() {
            let (send, receive) = channel();
            let shared = self.shared.clone();
            let started = std::thread::Builder::new()
                .name("liyab-sounds".into())
                .spawn(move || work(receive, shared));
            if started.is_ok() {
                self.orders = Some(send);
            }
        }
        let sent = self.orders.as_ref().is_some_and(|orders| orders.send(order).is_ok());
        if !sent {
            self.orders = None;
        }
    }

    /// Opens the sound device, so that the first sound of a scene is not late.
    pub fn warm(&mut self) {
        self.send(Order::Warm);
    }

    /// Plays a sound now, over whatever else is sounding.
    pub fn play(&mut self, sound: Sound, loudness: f32) {
        self.send(Order::Play(sound, loudness));
    }

    /// Plays every sound of a scene whose moment lies after `before` and not after `now`.
    pub fn play_due(&mut self, cues: &[Cue], before: f32, now: f32) {
        for (at, sound, loudness) in cues {
            if *at > before && *at <= now {
                self.play(*sound, *loudness);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: u32 = 48_000;

    /// How much of a pitch there is in a sound.
    fn strength(samples: &[f32], hz: f32) -> f32 {
        let (mut real, mut imaginary) = (0.0f64, 0.0f64);
        for (index, sample) in samples.iter().enumerate() {
            let turn = std::f64::consts::TAU * f64::from(hz) * index as f64 / f64::from(RATE);
            real += f64::from(*sample) * turn.cos();
            imaginary += f64::from(*sample) * turn.sin();
        }
        ((real * real + imaginary * imaginary).sqrt() / samples.len().max(1) as f64) as f32
    }

    #[test]
    fn every_sound_begins_and_ends_in_silence_and_stays_within_the_device() {
        for sound in ALL {
            let pcm = make(sound, RATE);
            let seconds = pcm.len() as f32 / RATE as f32;
            assert!((0.05..=2.1).contains(&seconds), "{sound:?} is {seconds} s long");
            assert!(pcm[0].abs() < 0.002, "{sound:?} begins at {}", pcm[0]);
            assert!(pcm[pcm.len() - 1].abs() < 0.002, "{sound:?} ends at {}", pcm[pcm.len() - 1]);
            let loudest = pcm.iter().fold(0.0f32, |most, value| most.max(value.abs()));
            assert!(loudest <= sound.peak() + 0.001, "{sound:?} reaches {loudest}");
            assert!(loudest > sound.peak() * 0.8, "{sound:?} only reaches {loudest}");
            assert!(pcm.iter().all(|value| value.is_finite()), "{sound:?} has a number that is none");
            // A sound made of notes has no click in it: the largest step from one sample
            // to the next is that of its highest note. The others have an edge of noise,
            // which is a click on purpose.
            let of_notes = matches!(
                sound,
                Sound::Wave
                    | Sound::Idea
                    | Sound::Verified
                    | Sound::LightOn
                    | Sound::LightOff
                    | Sound::Name
                    | Sound::Nod
                    | Sound::Goodbye
            );
            let step = pcm.windows(2).fold(0.0f32, |most, pair| most.max((pair[1] - pair[0]).abs()));
            assert!(!of_notes || step < 0.2, "{sound:?} jumps by {step}");
            assert_eq!(pcm, make(sound, RATE), "{sound:?} is not the same twice");
        }
    }

    #[test]
    fn each_sound_has_its_strength_where_it_is_meant_to() {
        // The two notes of the compiler's yes, and nothing much between them.
        let yes = make(Sound::Verified, RATE);
        assert!(strength(&yes, 1318.51) > 4.0 * strength(&yes, 1150.0));
        assert!(strength(&yes, 987.77) > 4.0 * strength(&yes, 1150.0));
        // The thud is low, and its bright edge is small beside it. It has its double in
        // it, for speakers that cannot give the low note itself.
        let thud = make(Sound::Whole, RATE);
        assert!(strength(&thud, 82.0) > 8.0 * strength(&thud, 3000.0));
        assert!(strength(&thud, 164.0) > 0.2 * strength(&thud, 82.0));
        // The bolt falls: what is high in its first tenth of a second is gone in its last.
        let bolt = make(Sound::Bolt, RATE);
        let (first, last) = (&bolt[..4800], &bolt[bolt.len() - 9600..]);
        assert!(strength(first, 1800.0) > 6.0 * strength(last, 1800.0));
        // The light going on is higher than the light going off.
        let (on, off) = (make(Sound::LightOn, RATE), make(Sound::LightOff, RATE));
        assert!(strength(&on, 1567.98) > 5.0 * strength(&on, 1174.66));
        assert!(strength(&off, 1174.66) > 5.0 * strength(&off, 1567.98));
        // The name ends on its highest note, the goodbye on its lowest.
        let name = make(Sound::Name, RATE);
        assert!(strength(&name, 1108.73) > 3.0 * strength(&name, 1000.0));
        let goodbye = make(Sound::Goodbye, RATE);
        let tail = &goodbye[goodbye.len() / 2..];
        assert!(strength(tail, 440.0) > strength(tail, 659.26));
        // No two keys are the same key.
        assert_ne!(make(Sound::Key(0), RATE), make(Sound::Key(1), RATE));
    }

    #[test]
    fn a_sound_is_the_same_length_at_any_rate() {
        for rate in [22_050, 44_100, 48_000, 96_000] {
            let pcm = make(Sound::Bolt, rate);
            let seconds = pcm.len() as f32 / rate as f32;
            assert!((seconds - 0.58).abs() < 0.001, "{seconds} s at {rate}");
            assert!(pcm.iter().all(|value| value.is_finite() && value.abs() <= 0.56), "at {rate}");
        }
    }

    #[test]
    fn a_scene_adds_up_without_passing_full_scale() {
        // Everything at once, each as loud as it goes: still within what a device gives.
        let everything: Vec<Cue> = ALL.iter().map(|sound| (0.1, *sound, 1.0)).collect();
        let whole = mix(&everything, 2.5, RATE);
        assert_eq!(whole.len(), 120_000);
        assert!(whole.iter().all(|value| value.abs() <= 1.0));
        assert!(whole[..4000].iter().all(|value| *value == 0.0), "it sounds before its moment");
        assert!(soft(0.5) == 0.5 && soft(3.0) <= 1.0 && soft(-3.0) >= -1.0);
        assert!(soft(0.9) < 0.9 && soft(0.9) > 0.8);
        // As a file it has its header and two bytes for each sample.
        let file = wav(&whole, RATE);
        assert_eq!(file.len(), 44 + whole.len() * 2);
        assert_eq!(&file[..4], b"RIFF");
        assert_eq!(&file[8..12], b"WAVE");
    }

    #[test]
    fn what_is_due_is_played_once_and_only_in_its_turn() {
        let shared = Arc::new(Shared::default());
        // No device is asked for: the orders are read as the worker would read them.
        let (send, receive) = channel();
        let mut effects = Effects {
            orders: Some(send),
            shared,
        };
        let cues: Vec<Cue> = vec![(0.5, Sound::Open, 1.0), (1.0, Sound::Bolt, 0.5), (2.0, Sound::Name, 1.0)];
        effects.play_due(&cues, -1.0, 0.4);
        assert!(receive.try_recv().is_err(), "a sound came before its moment");
        effects.play_due(&cues, 0.4, 1.0);
        let got: Vec<Sound> = receive
            .try_iter()
            .filter_map(|order| match order {
                Order::Play(sound, _) => Some(sound),
                Order::Warm => None,
            })
            .collect();
        assert_eq!(got, [Sound::Open, Sound::Bolt]);
        effects.play_due(&cues, 1.0, 1.5);
        assert!(receive.try_recv().is_err(), "a sound came twice");
    }
}
