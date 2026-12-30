//! What of the show would not work, before it starts (spec §4.14).

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use egui::{RichText, Ui};
use egui_phosphor::regular as icon;
use fl_engine::whole::Whole;
use fl_link::ToEngine;
use fl_model::{OutputId, Problem};

use super::screen::{Page, Request, Screen, Selected};
use super::settings::Section;
use super::view::{Damage, full_name};
use super::{theme, widgets};

/// The files that are being read to their end, or were.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Reading {
    done: usize,
    total: usize,
    ended: bool,
}

impl Screen {
    pub(super) fn open_check(&mut self) {
        self.page = Page::Check;
        self.capturing = None;
        self.ask(Request::Engine(ToEngine::Devices));
    }

    /// A file was read to its end, or cannot be (R53).
    pub fn set_whole(&mut self, file: &Path, whole: Result<Whole, String>) {
        let damage = match whole {
            Ok(Whole::Stopped) => return,
            Ok(Whole::Yes) => None,
            Ok(Whole::Short { secs, says }) => Some(Damage::Short { secs, says }),
            Err(error) => Some(Damage::Unreadable(error)),
        };
        if let Some(reading) = &mut self.reading {
            reading.done += 1;
        }
        self.view.set_damage(file, damage);
    }

    /// There are no more files to be read.
    pub fn end_reading(&mut self) {
        if let Some(reading) = &mut self.reading {
            reading.ended = true;
        }
    }

    pub(super) fn check_page(&mut self, ui: &mut Ui) {
        self.page_title(ui, &self.tr.t("check-title"));
        let problems = self.view.problems.clone();
        let fails = problems.iter().filter(|problem| problem.fails()).count();
        let (sign, text, colour) = match (fails, problems.len()) {
            (0, 0) => (icon::CHECK, self.tr.t("check-good"), theme::STANDBY_TEXT),
            (0, n) => (icon::INFO, self.tr.tn("check-look", n), theme::STANDBY_TEXT),
            (n, _) => (
                icon::WARNING,
                self.tr.tn("check-fails", n),
                theme::AMBER_TEXT,
            ),
        };
        let text = RichText::new(format!("{sign}  {text}"));
        ui.label(text.font(theme::semibold(16.0)).color(colour));
        ui.add_space(8.0);
        self.reading_line(ui);
        ui.add_space(8.0);
        for (n, problem) in problems.iter().enumerate() {
            if n == fails {
                widgets::subheading(ui, &self.tr.t("check-to-look"));
            }
            ui.push_id(n, |ui| self.problem(ui, *problem));
        }
    }

    fn reading_line(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| match self.reading {
            Some(reading) if !reading.ended => {
                if ui.button(self.tr.t("check-stop")).clicked() {
                    self.ask(Request::StopReading);
                }
                let (done, total) = (reading.done.to_string(), reading.total.to_string());
                let numbers = [("done", done.as_str()), ("total", total.as_str())];
                ui.label(self.tr.ta("check-reading", &numbers));
            }
            reading => {
                if ui.button(self.tr.t("check-read")).clicked() {
                    self.read_files();
                }
                if let Some(reading) = reading {
                    ui.label(self.tr.tn("check-read-done", reading.done));
                }
            }
        });
        widgets::note(ui, &self.tr.t("check-read-help"));
    }

    fn read_files(&mut self) {
        let mut seen = HashSet::new();
        let files = self.view.show.all_cues().filter_map(|cue| cue.source());
        let files: Vec<PathBuf> = files.filter(|file| seen.insert(*file)).cloned().collect();
        self.view.forget_damage();
        self.reading = Some(Reading {
            total: files.len(),
            ..Reading::default()
        });
        self.ask(Request::ReadWhole(files));
    }

    /// One line, which leads to where it is mended.
    fn problem(&mut self, ui: &mut Ui, problem: Problem) {
        let cue = match problem {
            Problem::NoScreen => return self.of_projection(ui, "check-no-screen"),
            Problem::NoVideo => return self.of_projection(ui, "check-no-video"),
            Problem::Lost(output) => return self.of_output(ui, "check-lost", output),
            Problem::Muted(output) => return self.of_output(ui, "check-muted", output),
            Problem::Unassigned(output) => return self.of_output(ui, "check-unassigned", output),
            Problem::Broken(cue)
            | Problem::Damaged(cue)
            | Problem::NoTarget(cue)
            | Problem::EmptyGroup(cue)
            | Problem::Blocked(cue)
            | Problem::NoOutput(cue)
            | Problem::PartIgnored(cue)
            | Problem::ChannelsIgnored(cue)
            | Problem::Outside(cue)
            | Problem::Circle(cue)
            | Problem::Unsent(cue, _)
            | Problem::Idle(cue)
            | Problem::Off(cue) => cue,
        };
        let what = match problem {
            Problem::Broken(_) => self.tr.t("check-broken"),
            Problem::Damaged(_) => match self.view.damage(cue) {
                Some(Damage::Short { secs, says }) => {
                    let (secs, says) = (format!("{secs:.1} s"), format!("{says:.1} s"));
                    self.tr
                        .ta("check-short", &[("secs", &secs), ("says", &says)])
                }
                Some(Damage::Unreadable(_)) | None => self.tr.t("check-damaged"),
            },
            Problem::NoTarget(_) => self.tr.t("check-no-target"),
            Problem::EmptyGroup(_) => self.tr.t("check-empty-group"),
            Problem::Blocked(_) => self.tr.t("check-blocked"),
            Problem::NoOutput(_) => self.tr.t("check-no-output"),
            Problem::ChannelsIgnored(_) => self.tr.t("check-channels"),
            Problem::PartIgnored(_) => self.tr.t("check-part"),
            Problem::Outside(_) => self.tr.t("check-outside"),
            Problem::Circle(_) => self.tr.t("check-circle"),
            Problem::Unsent(_, fault) => self.fault_text(fault),
            Problem::Idle(_) => self.tr.t("check-idle"),
            Problem::Off(_) => self.tr.t("check-off"),
            Problem::Lost(_)
            | Problem::Muted(_)
            | Problem::Unassigned(_)
            | Problem::NoScreen
            | Problem::NoVideo => String::new(),
        };
        let shown = self.view.show.cue(cue);
        let name = shown.map(full_name).unwrap_or_default();
        // What the file itself says goes under it.
        let more = match problem {
            Problem::Broken(_) => self.view.broken(cue).map(str::to_owned),
            Problem::Damaged(_) => match self.view.damage(cue) {
                Some(Damage::Unreadable(error)) => Some(error.clone()),
                _ => None,
            },
            Problem::Outside(_) => shown
                .and_then(|cue| cue.source())
                .map(|file| file.display().to_string()),
            _ => None,
        };
        if line(ui, problem.fails(), &name, &what, more.as_deref()) {
            self.page = Page::List;
            self.select(ui, Selected::Cue(cue));
            self.reveal = Some(Selected::Cue(cue));
        }
    }

    fn of_projection(&mut self, ui: &mut Ui, key: &str) {
        let name = self.tr.t("settings-projection");
        if line(ui, true, &name, &self.tr.t(key), None) {
            self.open_section(Section::Projection);
        }
    }

    fn of_output(&mut self, ui: &mut Ui, key: &str, output: OutputId) {
        let mut outputs = self.view.show.outputs.iter();
        let name = outputs
            .find(|one| one.id == output)
            .map(|output| output.name.clone())
            .unwrap_or_default();
        let what = match key {
            "check-lost" => self.tr.t("check-lost"),
            "check-muted" => self.tr.t("check-muted"),
            _ => self.tr.t("check-unassigned"),
        };
        if line(ui, key != "check-unassigned", &name, &what, None) {
            self.page = match key {
                "check-muted" => Page::Mixer,
                _ => Page::Outputs,
            };
        }
    }
}

/// Returns whether it was chosen.
fn line(ui: &mut Ui, fails: bool, name: &str, what: &str, more: Option<&str>) -> bool {
    let (sign, colour) = if fails {
        (icon::WARNING, theme::AMBER_TEXT)
    } else {
        (icon::INFO, theme::NEUTRAL_200)
    };
    let text = RichText::new(format!("{sign}  {name}: {what}")).color(colour);
    let response = ui.add(egui::Button::new(text).wrap());
    super::controls::named(&response, &format!("{name}: {what}"));
    if let Some(more) = more.filter(|more| !more.is_empty()) {
        widgets::note(ui, more);
    }
    response.clicked()
}
