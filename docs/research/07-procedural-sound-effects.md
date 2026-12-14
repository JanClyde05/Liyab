# 07-procedural-sound-effects

Asked on 13 December 2026, 23:30, of the search tool. An answer of this kind is a pointer to sources, not a source: see docs/LEARNED.md, entry 1.

## The question

Recipes for synthesising short interface and logo-ident sound effects with code, no samples: soft keyboard click, tick, whoosh (filtered noise sweep), riser, electric zap or lightning (noise bursts, FM, ring modulation), impact with a sub thump, sparkle and chime (bell partials, FM bell ratios), success arpeggio, power-down sweep, soft pop. For each give numbers: frequencies in Hz, envelope times in ms, filter cut-offs, modulation ratios. Add guidance on loudness for application sounds (peak dBFS, LUFS), on laptop speakers that cannot play below about 150 to 200 Hz, and on avoiding harshness. Use Andy Farnell's 'Designing Sound', sfxr and jsfxr, and game audio articles. Give sources.

## The answer

For interface sounds, design for laptop speakers by keeping sub-frequencies around 100-150 Hz and adding harmonics to ensure audibility. Use hard-gated tails to prevent muddying mixes. Aim for -16 to -38 LUFS in SFX-only contexts, or +13 to +17 dB over a quiet music bed [1][2][3]. Avoid harshness by low-passing noise and damping high partials [4][3].

For synthesis:

Whoosh: Pink noise low-passed at 4 kHz with a descending sine chirp (800 Hz to 200 Hz). Use a triangular envelope, peaking mid-duration [4][1].

Impact: A 50-290 ms swell into a 80 Hz sub-body, layered with a broadband transient. End with a hard gate [1][3].

Sparkle: Additive bells using inharmonic ratios (e.g., 1.0, 2.76, 5.4, 8.9) with high partials damped [1][3].

Click/Tick: Filtered noise (bandpass 1-10 kHz) with 0-5 ms attack and 6-25 ms decay. Use tonal partials at 5-8 kHz for "tink" qualities [1][2].

Zap: FM synthesis with a carrier of 880 Hz and a non-integer modulator ratio (e.g., 1.4 for bells, 3.5 for metallic dings), applying an index decay for a bright initial strike [3].

Riser: Combine a 40-90 Hz sub-swell with a low-passed noise band climbing from 2 kHz to 8 kHz. Use a concave volume envelope [4][1].

Power-down: Use a falling sine chirp with a high decay constant [3].

Sources: [4][1][2][3]

Sources:
- docs/motion-sfx-study.md
  https://github.com/Leonxlnx/earshot/blob/main/docs/motion-sfx-study.md
- Designing Sound
  Andy Farnell
  https://wp.ufpel.edu.br/labcomp/files/2022/09/PureData-Designing_Sound-Andy_Farnell.pdf
- earshot/forge/dsp.py
  https://github.com/Leonxlnx/earshot/blob/main/earshot/forge/dsp.py
- scripts/generate-manifesto-audio.mjs
  https://github.com/TomaTV/versuz/blob/main/scripts/generate-manifesto-audio.mjs
- DrPetter's homepage - Basic sound theory and synthesis
  https://www.drpetter.se/article_sound.html
