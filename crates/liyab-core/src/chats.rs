//! Round 30: what was asked of Lia and what she said, on this computer and nowhere else.
//!
//! The owner, 1 January 2027: "she needs a feature to not lose her chat histories, [...] just be cached into the user and can just delete it". Each
//! question with its answer is a line of JSON in `chats.jsonl` in Liyab's home, the newest last. A new one is added behind the others, so a computer that
//! loses power loses that one at most, and a line that does not read takes no other with it. Nothing is sent anywhere: whoever wants to give the
//! chats to somebody saves a copy.

use crate::tutor::{Answer, Kept};
use serde::{Deserialize, Serialize};
use std::io::Write;
use std::path::{Path, PathBuf};

/// So many are kept. Then the oldest go, a tenth at once, so that the file is not written anew at every question.
pub const MOST: usize = 3000;

/// A question and its answer.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Said {
    /// When it was, in milliseconds since 1970. No two have the same.
    pub at: u64,
    pub board: String,
    pub asked: String,
    pub answer: Kept,
    /// What the student said of it: it helped, or it was not what was asked.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub helped: Option<bool>,
}

impl Said {
    pub fn shown_again(&self) -> Answer {
        self.answer.shown_again(&self.asked, &self.board)
    }
}

#[derive(Default)]
pub struct Chats {
    /// Nothing where the chats live only as long as the program does.
    file: Option<PathBuf>,
    said: Vec<Said>,
}

impl Chats {
    /// The chats that are in a file, and none where it is not there.
    pub fn open(file: PathBuf) -> Chats {
        Chats { said: read(&file), file: Some(file) }
    }

    /// Chats that are not written down.
    pub fn for_now() -> Chats {
        Chats::default()
    }

    /// The oldest first.
    pub fn all(&self) -> &[Said] {
        &self.said
    }

    pub fn place_of(&self, at: u64) -> Option<usize> {
        self.said.iter().position(|said| said.at == at)
    }

    /// Writes one down behind the others. Gives when it was, which is its name.
    pub fn add(&mut self, mut said: Said) -> Result<u64, String> {
        said.at = said.at.max(self.said.last().map_or(0, |last| last.at + 1));
        let at = said.at;
        let line = serde_json::to_string(&said).map_err(|problem| problem.to_string())?;
        self.said.push(said);
        if self.said.len() > MOST {
            self.said.drain(..MOST / 10);
            return self.write_all().map(|()| at);
        }
        let Some(file) = &self.file else { return Ok(at) };
        let told = |problem: std::io::Error| format!("{}: {problem}", file.display());
        if let Some(folder) = file.parent() {
            std::fs::create_dir_all(folder).map_err(told)?;
        }
        let mut open = std::fs::OpenOptions::new().create(true).append(true).open(file).map_err(told)?;
        open.write_all(format!("{line}\n").as_bytes()).map_err(told)?;
        Ok(at)
    }

    /// Takes one away. Gives it back, for whoever thinks better of it.
    pub fn remove(&mut self, at: u64) -> Result<Option<Said>, String> {
        self.read_again();
        let Some(place) = self.place_of(at) else { return Ok(None) };
        let gone = self.said.remove(place);
        self.write_all().map(|()| Some(gone))
    }

    /// Puts one back where it was.
    pub fn put_back(&mut self, said: Said) -> Result<(), String> {
        self.read_again();
        let place = self.said.partition_point(|other| other.at < said.at);
        self.said.insert(place, said);
        self.write_all()
    }

    /// Takes all of them away, and the file as well.
    pub fn remove_all(&mut self) -> Result<(), String> {
        self.said.clear();
        match &self.file {
            Some(file) if file.exists() => std::fs::remove_file(file).map_err(|problem| format!("{}: {problem}", file.display())),
            _ => Ok(()),
        }
    }

    /// Writes down whether an answer helped.
    pub fn mark(&mut self, at: u64, helped: Option<bool>) -> Result<(), String> {
        self.read_again();
        let Some(place) = self.place_of(at) else { return Ok(()) };
        self.said[place].helped = helped;
        self.write_all()
    }

    /// Those that have every word of a search in them, the newest first. A search for nothing finds all.
    pub fn found(&self, search: &str) -> Vec<&Said> {
        let words: Vec<String> = search.to_lowercase().split_whitespace().map(str::to_string).collect();
        let has_all = |said: &&Said| {
            let all = format!("{} {} {} {}", said.asked, said.answer.title, said.answer.text, said.answer.code).to_lowercase();
            words.iter().all(|word| all.contains(word.as_str()))
        };
        self.said.iter().rev().filter(has_all).collect()
    }

    /// All of them for somebody to read, with the day and the hour of the place whose clock is so many minutes ahead.
    pub fn as_text(&self, minutes_ahead: i32) -> String {
        let mut text = String::from("My chats with Lia, from Liyab IDE\n");
        for said in &self.said {
            let when = When::of(said.at, minutes_ahead);
            text += &format!("\n{}\n{}, {}\nI asked: {}\n\n{}\n{}\n", "-".repeat(60), when.date(), when.clock(), said.asked, said.answer.title, said.answer.text);
            for rest in [&said.answer.also, &said.answer.code] {
                if !rest.is_empty() {
                    text += &format!("\n{rest}\n");
                }
            }
            if let Some(helped) = said.helped {
                text += if helped { "\nIt helped.\n" } else { "\nIt was not what I asked.\n" };
            }
        }
        text
    }

    /// All of them as a line of JSON each, as they stand in the file: what a program can learn from.
    pub fn as_lines(&self) -> String {
        self.said.iter().filter_map(|said| serde_json::to_string(said).ok()).map(|line| line + "\n").collect()
    }

    /// Writes a copy: lines of JSON where the name ends so, and text to read under every other name.
    pub fn copy_to(&self, file: &Path, minutes_ahead: i32) -> Result<(), String> {
        let is_for_a_program = file.extension().is_some_and(|ending| ending.eq_ignore_ascii_case("jsonl") || ending.eq_ignore_ascii_case("json"));
        let text = if is_for_a_program { self.as_lines() } else { self.as_text(minutes_ahead).replace('\n', "\r\n") };
        std::fs::write(file, text).map_err(|problem| format!("{}: {problem}", file.display()))
    }

    /// A second window of Liyab may have written since: its lines are not lost when this one writes all.
    fn read_again(&mut self) {
        if let Some(file) = self.file.as_ref().filter(|file| file.exists()) {
            self.said = read(file);
        }
    }

    /// Beside the file first, and then in its place, as the settings are.
    fn write_all(&self) -> Result<(), String> {
        let Some(file) = &self.file else { return Ok(()) };
        let told = |problem: std::io::Error| format!("{}: {problem}", file.display());
        if let Some(folder) = file.parent() {
            std::fs::create_dir_all(folder).map_err(told)?;
        }
        let beside = file.with_extension("jsonl.new");
        let text = self.as_lines();
        if std::fs::write(&beside, &text).and_then(|()| std::fs::rename(&beside, file)).is_ok() {
            return Ok(());
        }
        let _ = std::fs::remove_file(&beside);
        std::fs::write(file, text).map_err(told)
    }
}

/// The lines of a file that read, in the order of their time.
fn read(file: &Path) -> Vec<Said> {
    let Ok(bytes) = std::fs::read(file) else { return Vec::new() };
    let text = String::from_utf8_lossy(&bytes);
    let mut said: Vec<Said> = text.lines().filter_map(|line| serde_json::from_str(line.trim_start_matches('\u{feff}')).ok()).filter(|said: &Said| !said.asked.is_empty()).collect();
    said.sort_by_key(|said| said.at);
    said.dedup_by_key(|said| said.at);
    said
}

/// A day and an hour, as the clock on the wall has them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct When {
    /// The days since 1 January 1970.
    pub day: i64,
    pub hour: u32,
    pub minute: u32,
}

impl When {
    pub fn of(at: u64, minutes_ahead: i32) -> When {
        let minutes = i64::try_from(at / 60_000).unwrap_or(0) + i64::from(minutes_ahead);
        let of_the_day = u32::try_from(minutes.rem_euclid(24 * 60)).unwrap_or(0);
        When { day: minutes.div_euclid(24 * 60), hour: of_the_day / 60, minute: of_the_day % 60 }
    }

    pub fn clock(&self) -> String {
        format!("{}:{:02}", self.hour, self.minute)
    }

    /// "1 January 2027". The days are counted out as Howard Hinnant does it, in spans of 400 years that begin in March.
    pub fn date(&self) -> String {
        const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
        let days = self.day + 719_468;
        let (span, rest) = (days.div_euclid(146_097), days.rem_euclid(146_097));
        let year = (rest - rest / 1460 + rest / 36_524 - rest / 146_096) / 365;
        let of_the_year = rest - (365 * year + year / 4 - year / 100);
        let month = (5 * of_the_year + 2) / 153;
        let day = of_the_year - (153 * month + 2) / 5 + 1;
        let (month, next) = if month < 10 { (month + 3, 0) } else { (month - 9, 1) };
        format!("{day} {} {}", MONTHS[usize::try_from(month - 1).unwrap_or(0).min(11)], year + span * 400 + next)
    }

    /// "Today", "Yesterday", or the date.
    pub fn day_said(&self, now: &When) -> String {
        match now.day - self.day {
            0 => "Today".to_string(),
            1 => "Yesterday".to_string(),
            _ => self.date(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn in_a_folder(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("liyab-chats-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        folder.join("chats.jsonl")
    }

    fn said(at: u64, asked: &str, title: &str) -> Said {
        Said { at, board: "esp32-c3-supermini".into(), asked: asked.into(), answer: Kept::titled(title, "Words."), helped: None }
    }

    #[test]
    fn what_was_asked_is_there_again_when_liyab_is_opened_again() {
        let file = in_a_folder("again");
        let mut chats = Chats::open(file.clone());
        assert!(chats.all().is_empty());
        chats.add(said(1000, "servo code", "Servo: wires and code")).unwrap();
        // Two in the same moment are still two.
        let second = chats.add(said(1000, "\u{f1} and \"quotes\"", "OLED")).unwrap();
        assert_eq!(second, 1001);
        let opened = Chats::open(file.clone());
        assert_eq!(opened.all(), chats.all());
        assert_eq!(opened.all().len(), 2);
        let _ = std::fs::remove_dir_all(file.parent().unwrap());
    }

    #[test]
    fn a_line_that_was_cut_off_takes_no_other_with_it() {
        let file = in_a_folder("cut");
        let mut chats = Chats::open(file.clone());
        chats.add(said(1, "one", "One")).unwrap();
        let whole = std::fs::read_to_string(&file).unwrap();
        std::fs::write(&file, format!("{whole}{{\"at\":2,\"asked\":\"two\",\"ans\n\u{0}\u{0}\n{}", whole.replace("\"at\":1", "\"at\":3"))).unwrap();
        let opened = Chats::open(file.clone());
        assert_eq!(opened.all().iter().map(|said| said.at).collect::<Vec<_>>(), [1, 3]);
        let _ = std::fs::remove_dir_all(file.parent().unwrap());
    }

    #[test]
    fn one_or_all_can_be_taken_away_and_one_put_back() {
        let file = in_a_folder("away");
        let mut chats = Chats::open(file.clone());
        for (at, asked) in [(1, "one"), (2, "two"), (3, "three")] {
            chats.add(said(at, asked, "A title")).unwrap();
        }
        let gone = chats.remove(2).unwrap().unwrap();
        assert_eq!(gone.asked, "two");
        assert!(!std::fs::read_to_string(&file).unwrap().contains("two"), "it is gone from the file as well");
        // What a second window wrote meanwhile stays.
        Chats::open(file.clone()).add(said(4, "four", "A title")).unwrap();
        chats.put_back(gone).unwrap();
        assert_eq!(Chats::open(file.clone()).all().iter().map(|said| said.asked.as_str()).collect::<Vec<_>>(), ["one", "two", "three", "four"]);
        chats.mark(3, Some(false)).unwrap();
        assert_eq!(Chats::open(file.clone()).all()[2].helped, Some(false));
        chats.remove_all().unwrap();
        assert!(!file.exists() && chats.all().is_empty());
        let _ = std::fs::remove_dir_all(file.parent().unwrap());
    }

    #[test]
    fn a_search_finds_the_newest_first_and_by_every_word() {
        let mut chats = Chats::for_now();
        chats.add(said(1, "how do I use a servo", "Servo: wires and code")).unwrap();
        chats.add(said(2, "oled code", "OLED display: wires and code")).unwrap();
        chats.add(said(3, "servo and oled", "Both")).unwrap();
        let asked = |search: &str| chats.found(search).iter().map(|said| said.at).collect::<Vec<_>>();
        assert_eq!(asked(""), [3, 2, 1]);
        assert_eq!(asked("SERVO"), [3, 1]);
        assert_eq!(asked("servo code"), [1]);
        assert!(asked("stepper").is_empty());
    }

    #[test]
    fn the_oldest_go_when_there_are_too_many() {
        let mut chats = Chats::for_now();
        for at in 0..=MOST as u64 {
            chats.add(said(at + 1, "again", "A title")).unwrap();
        }
        assert_eq!(chats.all().len(), MOST + 1 - MOST / 10);
        assert_eq!(chats.all()[0].at, MOST as u64 / 10 + 1);
    }

    #[test]
    fn a_day_is_said_as_people_say_it() {
        // 1 January 2027, 05:02:36 in Greenwich, is 13:02 in the Philippines.
        let now = When::of(1_798_779_756_000, 480);
        assert_eq!((now.clock().as_str(), now.date().as_str()), ("13:02", "1 January 2027"));
        let before = When::of(1_798_779_756_000 - 14 * 3_600_000, 480);
        assert_eq!((before.clock().as_str(), before.day_said(&now).as_str()), ("23:02", "Yesterday"));
        assert_eq!(now.day_said(&now), "Today");
        assert_eq!(When::of(951_782_400_000, 0).date(), "29 February 2000");
        assert_eq!(When::of(0, -60).date(), "31 December 1969");
    }

    #[test]
    fn a_copy_can_be_read_by_a_person_and_by_a_program() {
        let mut chats = Chats::for_now();
        let at = chats.add(said(1_798_779_756_000, "servo code", "Servo: wires and code")).unwrap();
        chats.mark(at, Some(true)).unwrap();
        let text = chats.as_text(480);
        assert!(text.contains("1 January 2027, 13:02") && text.contains("I asked: servo code") && text.contains("It helped."), "{text}");
        let read: Said = serde_json::from_str(chats.as_lines().trim()).unwrap();
        assert_eq!(read, chats.all()[0]);
    }
}
