# Privacy policy of Liyab IDE

Liyab IDE is made by Jan Clyde T. Talosig. This policy is for Liyab IDE 0.1.0 for Windows,
and holds from 1 January 2027.

## In short

Liyab collects nothing about you. It has no account, no analytics, no advertising and no
tracking. It sends nothing about you, your computer or your programs to anyone.

## What Liyab downloads, and only when you ask

- **Get ready.** When you press Get ready, Liyab downloads the free tools your board needs:
  rustup and Rust from rust-lang.org, the crates your sketches use from crates.io, and for the
  ESP32, ESP32-S2 and ESP32-S3, Espressif's Rust and tools from github.com. When Microsoft's
  C++ Build Tools are missing for those three, Liyab starts Microsoft's own installer, which
  downloads from Microsoft and shows Microsoft's licence.
- **Verify.** When a sketch names a crate that is not on your computer yet, Verify downloads it
  from crates.io.

These sites see what any website sees when a computer asks it for a file: the address of your
internet connection and the file asked for. What they do with it is in their own policies:

- Rust: https://foundation.rust-lang.org/policies/privacy-policy/
- crates.io: https://crates.io/policies
- GitHub: https://docs.github.com/site-policy/privacy-policies/github-general-privacy-statement
- Microsoft: https://privacy.microsoft.com/

## What stays on your computer

- Your sketches, in `Documents\Liyab` or wherever you save them.
- Liyab's settings, the tools Get ready installed and what the compiler made, in Liyab's own
  folder. When Liyab came from the Microsoft Store, Windows removes that folder when Liyab is
  uninstalled.
- What your boards send over USB, shown in the serial monitor. Liyab does not keep it.
- Your chats with Lia: what you asked, what she answered, and whether you pressed It helped or
  Not this. Lia works on your computer only, and nothing you ask her leaves it. The chats are kept
  so that you find an answer again, in the file `chats.jsonl` in Liyab's own folder. In Ask, the
  page of your chats deletes one of them or all of them, writes a copy for you, or stops keeping
  new ones. A question she had no note for also goes into `unanswered.txt` beside it, and deleting
  all chats deletes that list as well.

## Telling us about a wrong answer

Report, the button under an answer of Lia's, opens a page in your web browser with your question
and her answer filled in, to make an issue on GitHub. Nothing is sent unless you send it there
yourself, and then GitHub's privacy statement applies.

## Children

Liyab is made for students. It does not ask for or collect personal information from anyone,
of any age.

## Changes and questions

A new version of this policy will be in the same place, with its date. Questions about it:
https://github.com/JanClyde05/Liyab/issues
