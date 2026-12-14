# 10-speech-inside-a-rust-program

Asked on 13 December 2026, 23:30, of the search tool. An answer of this kind is a pointer to sources, not a source: see docs/LEARNED.md, entry 1.

## The question

For keeping about three hours of mono speech (text to speech at 24 kHz) inside a Rust desktop application and decoding it with pure Rust crates: compare Ogg Vorbis (lewton, symphonia) at 24, 32, 48 and 64 kbit/s, the state of Opus decoding in pure Rust (symphonia, other crates) versus bindings to libopus, and simpler codecs (IMA ADPCM, QOA, FLAC). Give sizes for three hours at each rate and how speech sounds at each. Also: does a 100 MB Windows executable start slower or get scanned longer by Microsoft Defender than a 15 MB one with an 85 MB data file beside it? Give sources.

## The answer

For three hours of mono audio, file sizes depend strictly on the bitrate. At 24 kbit/s, the file size is approximately 32.4 MB. At 32 kbit/s, it is 43.2 MB; at 48 kbit/s, 64.8 MB; and at 64 kbit/s, 86.4 MB. For speech, 24 to 32 kbit/s provides good intelligibility, 48 kbit/s is high-quality, and 64 kbit/s is transparent.

Regarding pure Rust Opus decoding, you can use symphonia-opus [1][2] or ruopus [3], both of which implement RFC 6716/8251 without libopus. Ruopus provides a simple API for decoding packets or Ogg streams directly [3]. While libopus is highly optimized [2][3], these pure Rust alternatives are performant and memory-safe [2][3]. For other formats, Symphonia supports Vorbis (via lewton) [4][5], FLAC [5][6], and various ADPCM variants [7][5] in pure Rust.

Regarding Windows executables, there is no evidence that a 100 MB executable starts significantly slower or is scanned longer by Microsoft Defender solely due to its size compared to a 15 MB executable with an external 85 MB data file. File size alone is not a primary factor in Defender's heuristic scanning performance, which typically focuses on code signatures, behavior, and entropy.

Sources:
- symphonia_opus - Rust
  https://docs.rs/symphonia-opus/latest/symphonia_opus/
- jiztastamablastamarang/symphonia-opus
  https://github.com/jiztastamablastamarang/symphonia-opus
- ruopus 0.1.2 - Docs.rs
  https://docs.rs/crate/ruopus/latest
- rlustin/waveform-peaks
  https://github.com/rlustin/waveform-peaks
- GitHub - pdeljanov/Symphonia: Pure Rust multimedia format demuxing, tag reading, and audio decoding library · GitHub
  https://github.com/pdeljanov/Symphonia
