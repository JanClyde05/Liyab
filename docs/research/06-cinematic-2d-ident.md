# 06-cinematic-2d-ident

Asked on 13 December 2026, 23:30, of the search tool. An answer of this kind is a pointer to sources, not a source: see docs/LEARNED.md, entry 1.

## The question

Concrete techniques for a 5 to 8 second 2D animated app intro (logo ident) that feels cinematic: virtual camera moves in 2D (push-in, pull-back, whip pan, tracking, parallax layers, simulated depth of field, dolly zoom, camera shake with decay, slight roll), easing (ease-out cubic and expo, back/overshoot, critically damped spring), anticipation, follow-through, smear frames, impact frames and hit-stop, flashes, bloom and glow, particles, vignette and letterbox, and timing guidance in milliseconds at 60 fps. Also how to place sound effects against the picture. Use Disney's 12 principles, Material Design motion guidance, 'Juice it or lose it', Vlambeer's 'The art of screenshake', and motion design teaching sources. Give sources.

## The answer

To create a cinematic 5 to 8 second 2D logo ident at 60 fps, follow these techniques for movement, timing, and sound.

For camera moves, use a push-in (scale 1.0 to 1.08 over the shot) or parallax layers (moving far layers at 20-40% speed of near layers) to create depth [1][2]. Use a snap-zoom (4 frames, hard ease-out) for high-energy hits and a whip-pan (0.3s) for transitions [2]. All camera moves should utilize `power3.inOut` or `camera` curves for organic motion [1].

For movement, apply anticipation (a 20-30% counter-movement or scale dip) to all primary elements [3][4][5]. Use `power3.out` or `expo.out` for entrances and critically damped springs for landing [1][3]. Follow-through should occupy 30% of the timeline, with staggered delays of 35-70ms between elements in the hierarchy [3]. Hold for at least 0.5s to 1s after movement to ensure readability [1].

Sync audio transients 33-66ms after the corresponding visual hit [1]. Use 12 key poses for a narrative sequence [3]. To ensure cinematic quality, use a vignette and simulated depth of field to direct focus, and ensure motion blur is applied only to fast movements, never to text or slow drifts [1][6]. Avoid robotic, uniform timing by ensuring large parts move slower than small ones [3][4].

Sources:
- Motion craft: easing, timing, stagger, holds, camera moves and what reads as cheap · showtime
  https://faviovazquez.github.io/showtime/docs/motion-craft.html
- Camera & space · Motion Atlas · MotionWritten
  https://motionwritten.com/atlas/camera/
- references/twelve-principles-for-logos.md
  https://github.com/nolangz/pixel2motion/blob/main/references/twelve-principles-for-logos.md
- Motion blur will not fix a floaty logo · Addaly
  https://addaly.com/learn/motion-and-audio/weight-comes-from-spacing
- The 12 Principles of Animation, With Motion Graphics Examples | Thebes Guide
  2026-09-19
  https://thebes.international/en/guide/12-principles-of-animation.html
