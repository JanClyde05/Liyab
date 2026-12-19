//! Get ready: the card at the top of Tools that installs what the board still needs.
//!
//! A student who installed Liyab from the Store has no Rust. This card says, before
//! anything is fetched, what will be installed, from where, how much it is and where it
//! goes, and does nothing until the button is pressed. While it works, each step shows how
//! far it has come and the last line its tool said; it can be stopped, and pressed again
//! after a dropped connection to go on from where it was. The work itself is
//! `liyab_core::setup`, the same as `liyab-check setup`.

use crate::app::{App, Tone};
use crate::icons::Icon;
use crate::studio::Cue;
use crate::theme;
use crate::widgets::{self, Entry, Look, Picture};
use egui::{Color32, Ui};
use liyab_core::setup::{self, Event, Plan};
use liyab_core::toolchain;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepState {
    Waiting,
    Running,
    Done,
    Failed,
}

/// Get ready, once it was pressed: for which board, the plan it follows and how far it is.
pub struct Ready {
    pub board: &'static str,
    pub plan: Plan,
    pub job: Option<setup::Job>,
    pub states: Vec<StepState>,
    /// The last line a tool said, for the step that is running.
    pub line: String,
    /// How it ended: nothing while it works.
    pub outcome: Option<Result<(), String>>,
    pub started_at: f64,
}

impl App {
    /// Whether Get ready is at work.
    pub fn getting_ready(&self) -> bool {
        self.ready.as_ref().is_some_and(|ready| ready.job.is_some())
    }

    /// Starts Get ready for the board that is chosen, after the student pressed the button.
    pub fn get_ready(&mut self) {
        if self.getting_ready() {
            return;
        }
        let plan = setup::plan(self.board, &self.found, &self.paths);
        if plan.steps.is_empty() {
            return;
        }
        let job = setup::start(&plan, &self.paths, self.board);
        self.ready = Some(Ready {
            board: self.board.id,
            states: vec![StepState::Waiting; plan.steps.len()],
            plan,
            job: Some(job),
            line: String::new(),
            outcome: None,
            started_at: self.now(),
        });
        self.studio.touch(Icon::Spark, self.now());
        self.note("Getting this computer ready. You can go on reading or writing while it works.");
    }

    pub fn stop_getting_ready(&mut self) {
        if let Some(job) = self.ready.as_ref().and_then(|ready| ready.job.as_ref()) {
            job.stop();
        }
    }

    /// Takes the news of Get ready, every frame. What its tools say also goes into Output,
    /// under the editor, where all of it can be read: the card has room for one line.
    pub fn hear_ready(&mut self) {
        let mut finished = None;
        let mut said: Vec<(Tone, String)> = Vec::new();
        {
            let Some(ready) = self.ready.as_mut() else {
                return;
            };
            let Some(job) = &ready.job else {
                return;
            };
            let count = ready.plan.steps.len();
            for event in job.poll() {
                match event {
                    Event::Started(index) => {
                        if let Some(state) = ready.states.get_mut(index) {
                            *state = StepState::Running;
                        }
                        ready.line.clear();
                        if let Some(step) = ready.plan.steps.get(index) {
                            said.push((Tone::Ours, format!("Get ready, step {} of {count}: {}", index + 1, step.title)));
                        }
                    }
                    Event::Line(line) => {
                        if !setup::is_progress(&line) {
                            said.push((Tone::Dim, line.clone()));
                        }
                        ready.line = line;
                    }
                    Event::Done(index) => {
                        if let Some(state) = ready.states.get_mut(index) {
                            *state = StepState::Done;
                        }
                        if let Some(step) = ready.plan.steps.get(index) {
                            said.push((Tone::Good, format!("Done: {}", step.title)));
                        }
                    }
                    Event::Failed(index, why) => {
                        if let Some(state) = ready.states.get_mut(index) {
                            *state = StepState::Failed;
                        }
                        said.push((Tone::Bad, why.clone()));
                        ready.outcome = Some(Err(why));
                    }
                    Event::Finished(all) => finished = Some(all),
                }
            }
        }
        for (tone, text) in said {
            if tone == Tone::Dim {
                // A tool's own line stays whole, as the compiler's do.
                self.push(tone, text);
            } else {
                self.tell(tone, text);
            }
        }
        let Some(all) = finished else {
            return;
        };
        let Some(ready) = self.ready.as_mut() else {
            return;
        };
        ready.job = None;
        if all {
            ready.outcome = Some(Ok(()));
        } else if ready.outcome.is_none() {
            ready.outcome = Some(Err("Stopped. What was finished is kept: press Get ready to go on.".to_string()));
        }
        // What is installed has changed: everything that asks reads it anew.
        self.found = toolchain::look(&self.paths);
        if all {
            self.react(Cue::Built);
            self.note("Ready. Press Verify to check your program.");
        } else {
            self.studio.caution(self.now());
        }
    }

    /// The card at the top of Tools. It is there while something the board needs to build
    /// is missing, while Get ready works, and after it ended, until another board is chosen.
    pub fn get_ready_card(&mut self, ui: &mut Ui) {
        let calm = self.settings.reduced_motion;
        let ours = self
            .ready
            .as_ref()
            .is_some_and(|ready| ready.board == self.board.id);
        let missing = toolchain::first_missing(self.board, &self.found, false).is_some();
        if !missing && !ours {
            return;
        }
        if !ours {
            self.ready_offer(ui, calm);
            return;
        }
        let now = self.now();
        let Some(ready) = self.ready.as_ref() else {
            return;
        };
        let working = ready.job.is_some();
        let outcome = ready.outcome.clone();
        let mut stop = false;
        let mut again = false;
        let mut verify = false;
        widgets::card(ui, Some(theme::EMBER), |ui| {
            let title = match (&outcome, working) {
                (_, true) => "Getting this computer ready",
                (Some(Ok(())), _) => "This computer is ready",
                _ => "Get ready stopped",
            };
            widgets::words(ui, title, theme::medium(14.0), theme::TEXT);
            widgets::words(
                ui,
                &format!("for the {}", self.board.name),
                theme::body(11.5),
                theme::TEXT_DIM,
            );
            ui.add_space(6.0);
            // Why it stopped and what to do come first, where a small screen shows them.
            if let (Some(Err(why)), false) = (&outcome, working) {
                widgets::words(ui, why, theme::body(12.0), theme::AMBER);
                ui.add_space(4.0);
                widgets::words(
                    ui,
                    "All it said is in Output, under the editor.",
                    theme::body(11.5),
                    theme::TEXT_DIM,
                );
                ui.add_space(4.0);
                again = widgets::button(ui, Some(Icon::Restore), "Get ready again", Look::Primary, true)
                    .on_hover_text("Goes on from where it stopped: what is there already is not fetched again.")
                    .clicked();
                ui.add_space(6.0);
            }
            for (step, state) in ready.plan.steps.iter().zip(&ready.states) {
                let (icon, tint, mark) = match state {
                    StepState::Waiting => (Icon::Clock, theme::TEXT_FAINT, "to do"),
                    StepState::Running => (Icon::Spark, theme::EMBER, "working"),
                    StepState::Done => (Icon::Tick, theme::GREEN, "done"),
                    StepState::Failed => (Icon::Cross, theme::RED, "stopped here"),
                };
                let running = *state == StepState::Running;
                let under = if running && !ready.line.is_empty() {
                    ready.line.clone()
                } else {
                    step.detail.clone()
                };
                let marks: [(&str, Color32, Option<Icon>); 1] = [(mark, tint, None)];
                widgets::entry(
                    ui,
                    Entry {
                        picture: Picture::Icon(icon),
                        tint,
                        title: &step.title,
                        under: &under,
                        under_rows: 2,
                        marks: &marks,
                        selected: running,
                        enabled: true,
                        raised: true,
                        right_room: 0.0,
                        calm,
                    },
                );
            }
            ui.add_space(6.0);
            match (&outcome, working) {
                (_, true) => {
                    let seconds = (now - ready.started_at).max(0.0) as u64;
                    widgets::words(
                        ui,
                        &format!(
                            "{} min {:02} s so far. You can go on reading or writing while it works.",
                            seconds / 60,
                            seconds % 60
                        ),
                        theme::body(11.5),
                        theme::TEXT_DIM,
                    );
                    ui.add_space(4.0);
                    stop = widgets::button(ui, Some(Icon::Stop), "Stop", Look::Quiet, true)
                        .on_hover_text("Stops what is running now. What was finished is kept, and Get ready goes on from there when it is pressed again.")
                        .clicked();
                }
                (Some(Ok(())), _) => {
                    // Words that wrap: a mark is one line, and a long one widened the column.
                    widgets::words(
                        ui,
                        "Rust and the crates for this board are installed.",
                        theme::body(12.0),
                        theme::GREEN,
                    );
                    ui.add_space(4.0);
                    verify = widgets::button(ui, Some(Icon::Verify), "Verify my program", Look::Primary, !self.building())
                        .on_hover_text("Builds the sketch in the editor for this board.")
                        .clicked();
                }
                (Some(Err(_)), _) | (None, false) => {}
            }
        });
        ui.add_space(8.0);
        if stop {
            self.stop_getting_ready();
        }
        if again {
            self.ready = None;
            self.found = toolchain::look(&self.paths);
            self.get_ready();
        }
        if verify {
            self.verify(false);
        }
    }

    /// What Get ready would do, before anything is done: how much in all and the button
    /// first, where a laptop's screen shows them without scrolling, then each step.
    fn ready_offer(&mut self, ui: &mut Ui, calm: bool) {
        let plan = setup::plan(self.board, &self.found, &self.paths);
        let mut start = false;
        widgets::card(ui, Some(theme::EMBER), |ui| {
            widgets::words(ui, "Get this computer ready", theme::medium(14.0), theme::TEXT);
            widgets::words(
                ui,
                &format!("for the {}", self.board.name),
                theme::body(11.5),
                theme::TEXT_DIM,
            );
            ui.add_space(6.0);
            for sentence in &plan.cannot {
                widgets::words(ui, sentence, theme::body(12.0), theme::AMBER);
                ui.add_space(4.0);
            }
            if plan.steps.is_empty() {
                return;
            }
            widgets::words(
                ui,
                "Liyab can fetch and install what this board still needs.",
                theme::body(12.0),
                theme::TEXT,
            );
            widgets::words(ui, &plan.summary(), theme::body(12.0), theme::TEXT_DIM);
            ui.add_space(6.0);
            start = widgets::button(ui, Some(Icon::Spark), "Get ready", Look::Primary, true)
                .on_hover_text("Fetches and installs what is listed below, into Liyab's own folder.")
                .clicked();
            ui.add_space(4.0);
            widgets::words(
                ui,
                "Everything goes into Liyab's own folder; nothing else on this computer changes. It needs the internet once, and can be stopped at any time.",
                theme::body(11.0),
                theme::TEXT_FAINT,
            );
            ui.add_space(6.0);
            for step in &plan.steps {
                let size = format!(
                    "about {} to fetch",
                    setup::megabytes(step.download_mb)
                );
                let marks: [(&str, Color32, Option<Icon>); 1] = [(&size, theme::TEXT_DIM, None)];
                widgets::entry(
                    ui,
                    Entry {
                        picture: Picture::Icon(Icon::Clock),
                        tint: theme::EMBER,
                        title: &step.title,
                        under: &step.detail,
                        under_rows: 2,
                        marks: &marks,
                        selected: false,
                        enabled: true,
                        raised: true,
                        right_room: 0.0,
                        calm,
                    },
                )
                .on_hover_text(&step.detail);
            }
        });
        ui.add_space(8.0);
        if start {
            self.get_ready();
        }
    }
}
