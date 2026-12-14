# 03-guided-tutorials-in-tools

Asked on 13 December 2026, 23:30, of the search tool. An answer of this kind is a pointer to sources, not a source: see docs/LEARNED.md, entry 1.

## The question

Evidence and best practice for in-app guided tutorials in complex desktop tools and IDEs: coach marks, spotlight overlays that dim the rest of the screen, pointers and arrows, interactive walkthroughs, learn-by-doing checklists. Include Mayer's multimedia learning principles (signaling, segmenting, modality, spatial and temporal contiguity, redundancy, pre-training, coherence) with reported effect sizes, Nielsen Norman Group guidance on onboarding and on instructional overlays, and how JetBrains IDE Features Trainer, VS Code Walkthroughs, Figma, Blender, Scratch and Duolingo do it. End with a concrete checklist of dos and don'ts, with sources.

## The answer

Effective in-app guidance for complex tools relies on context-sensitive pull revelations rather than intrusive, upfront tutorials [1]. Multimedia learning principles offer strong evidence for design: maximize learning with signaling (highlighting essentials, d=0.46), segmenting (breaking into self-paced parts, d=0.70), and providing pre-training (d=0.46) [2]. Incorporating learn-by-doing—where users perform the task inside the interface—is significantly more effective than showing passive instructions, with stencils or interactive walkthroughs improving completion times by up to 26% and reducing errors [1][3].

For complex IDEs and software:
Do design pull revelations triggered by user actions, allowing for easy dismissal and later recall [1].
Do use stencils or spotlight overlays that dim the screen, but ensure they are visually distinct from the UI to avoid confusion [4][5][3].
Do limit tours to three steps maximum and provide clear navigation (back/next/done) [5].
Do force practice over passive observation to improve long-term retention [1].
Do not chain tips or use push revelations that interrupt active workflows [4][1].
Do not force users to memorize information; keep instructions visible alongside the required task to reduce cognitive load [4][1].

Sources:
- Onboarding Tutorials vs. Contextual Help - NN/G
  Page Laubheimer | 2023-02-12
  https://www.nngroup.com/articles/onboarding-tutorials/
- Using multimedia for e‐learning - Mayer - 2017 - Journal of Computer Assisted Learning - Wiley Online Library
  R.E. Mayer | 2017-06-13
  https://onlinelibrary.wiley.com/doi/10.1111/jcal.12197
- Stencils-Based Tutorials: Design and Evaluation
  caitlin
  https://www.cs.cmu.edu/~caitlin/kelleherCHI05.pdf
- Instructional Overlays and Coach Marks for Mobile Apps - NN/G
  Aurora Harley | 2014-02-16
  https://www.nngroup.com/articles/mobile-instructional-overlay/
- Spotlight - Usage - Components - Atlassian Design
  https://atlassian.design/components/spotlight/usage
