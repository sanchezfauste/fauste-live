//! What happened in a show, in words (I1).

use std::time::Instant;

use fl_engine::director::{EngineNotice, Happened, Record};
use fl_model::{Command, Config, CueId, Fault, Mode, Notice, Show, Unsent};
use fl_store::{Reporter, SaveEvent};

use crate::ui::i18n::I18n;

/// The report of the show, from the moment that Show starts until it ends.
pub struct Report {
    reporter: Reporter,
    on: bool,
    language: String,
    tr: I18n,
}

fn moment(at: Instant) -> jiff::ZonedDateTime {
    let ago = jiff::SignedDuration::try_from(at.elapsed()).unwrap_or_default();
    let now = jiff::ZonedDateTime::now();
    now.checked_sub(ago).unwrap_or(now)
}

impl Report {
    pub fn new(reporter: Reporter) -> Self {
        Self {
            reporter,
            on: false,
            language: String::new(),
            tr: I18n::new(""),
        }
    }

    /// Another show is open, in this mode.
    pub fn open(&mut self, mode: Mode, show: &Show, config: &Config) {
        self.end();
        if mode == Mode::Show {
            self.start(Instant::now(), show, config);
        }
    }

    fn start(&mut self, at: Instant, show: &Show, config: &Config) {
        // A report is in one language.
        if self.language != config.interface.language {
            self.language.clone_from(&config.interface.language);
            self.tr = I18n::new(&self.language);
        }
        let columns = [
            "report-time",
            "report-what",
            "report-number",
            "report-cue",
            "report-more",
        ];
        let columns = columns.map(|key| self.tr.t(key)).to_vec();
        let stamp = moment(at).strftime("%Y-%m-%d %H-%M-%S").to_string();
        let kept = config.report.kept;
        self.reporter.start(&stamp, &show.name, kept, columns);
        self.on = true;
        self.row(
            at,
            self.tr.t("report-show-starts"),
            None,
            show,
            String::new(),
        );
    }

    pub fn end(&mut self) {
        self.on = false;
        self.reporter.end();
    }

    fn row(&self, at: Instant, what: String, cue: Option<CueId>, show: &Show, more: String) {
        if !self.on {
            return;
        }
        let time = moment(at).strftime("%H:%M:%S%.3f").to_string();
        let cue = cue.and_then(|cue| show.cue(cue));
        let number = cue.map_or_else(String::new, |cue| cue.number.clone());
        let name = cue.map_or_else(String::new, crate::ui::view::name_of);
        self.reporter.row(vec![time, what, number, name, more]);
    }

    pub fn records(&mut self, records: Vec<Record>, show: &Show, config: &Config) {
        for Record { at, what } in records {
            match what {
                Happened::Operator(command) if matches!(*command, Command::SetMode(Mode::Show)) => {
                    if !self.on {
                        self.start(at, show, config);
                    }
                }
                Happened::Operator(command)
                    if matches!(*command, Command::SetMode(Mode::Rehearsal)) =>
                {
                    self.row(at, self.tr.t("report-show-ends"), None, show, String::new());
                    self.end();
                }
                what => {
                    if let Some((what, cue)) = in_words(&self.tr, &what) {
                        self.row(at, what, cue, show, String::new());
                    }
                }
            }
        }
    }

    pub fn notice(&self, notice: &EngineNotice, show: &Show) {
        if !self.on {
            return;
        }
        let tr = &self.tr;
        let now = Instant::now();
        let mut more = String::new();
        let (what, cue) = match notice {
            EngineNotice::Show(notice) => match notice {
                Notice::EndOfList => (tr.t("end-of-list"), None),
                Notice::TooSoon => (tr.t("go-too-soon"), None),
                Notice::Broken(cue) => (tr.t("report-broken"), Some(*cue)),
                Notice::Loading(cue) => (tr.t("report-loading"), Some(*cue)),
                Notice::NothingSounding(cue) => (tr.t("report-no-target"), Some(*cue)),
                Notice::TooManyVoices(cue) => (tr.t("report-too-many"), Some(*cue)),
                Notice::AtItsTime(cue) => (tr.t("report-at-time"), Some(*cue)),
                Notice::Missed(cue) => (tr.t("report-missed"), Some(*cue)),
                Notice::JustFired(cue) => (tr.t("report-just-fired"), Some(*cue)),
                // Of an edit, which is not of the show.
                Notice::CueSounding(_) | Notice::LastOutput | Notice::Locked => return,
            },
            EngineNotice::DeviceLost { name, .. } => {
                more.clone_from(name);
                (tr.t("report-lost"), None)
            }
            EngineNotice::DeviceBack { device } => {
                more.clone_from(&device.device);
                (tr.t("report-back"), None)
            }
            EngineNotice::NoRealtime { .. } => (tr.t("no-realtime"), None),
            EngineNotice::NotSent { cue, to, why } => {
                let why = match why {
                    Unsent::Late => tr.t("not-sent-late"),
                    Unsent::Failed(error) => error.clone(),
                    Unsent::Fault(fault) => tr.t(fault_key(*fault)),
                };
                more = format!("{to}: {why}");
                (tr.t("report-not-sent"), Some(*cue))
            }
            // Of the operator, not of the show (R58).
            EngineNotice::Listen(_) => return,
            EngineNotice::FileFailed { cue, error } => {
                more.clone_from(error);
                (tr.t("report-file"), Some(*cue))
            }
        };
        self.row(now, what, cue, show, more);
    }

    /// Something could not be projected (R120).
    #[cfg(not(target_os = "android"))]
    pub fn not_seen(&self, file: &std::path::Path, why: &str, show: &Show) {
        let mut cues = show.all_cues();
        let cue = cues.find(|cue| cue.is_seen() && cue.source().is_some_and(|own| own == file));
        let what = self.tr.t("report-not-seen");
        let cue = cue.map(|cue| cue.id);
        self.row(Instant::now(), what, cue, show, why.to_owned());
    }

    #[cfg(not(target_os = "android"))]
    pub fn projection(&self, status: &fl_link::ProjectionStatus, show: &Show) {
        let what = if status.fallen {
            "projection-fallen"
        } else if status.lost {
            "projection-lost"
        } else {
            "report-projection-back"
        };
        let what = self.tr.t(what);
        self.row(Instant::now(), what, None, show, String::new());
    }

    /// The output of a destination was unplugged, or is there again (R135).
    pub fn destination(&self, name: &str, lost: bool, show: &Show) {
        let key = match lost {
            true => "destination-lost",
            false => "destination-back",
        };
        let what = self.tr.ta(key, &[("name", name)]);
        self.row(Instant::now(), what, None, show, String::new());
    }

    pub fn save(&self, event: &SaveEvent, show: &Show) {
        if let SaveEvent::Failed { error, .. } = event {
            let what = self.tr.t("saved-failed");
            self.row(Instant::now(), what, None, show, error.clone());
        }
    }
}

pub(crate) fn fault_key(fault: Fault) -> &'static str {
    match fault {
        Fault::Malformed => "fault-malformed",
        Fault::Unknown => "fault-unknown",
        Fault::Unreachable => "fault-unreachable",
        Fault::Itself => "fault-itself",
    }
}

fn in_words(tr: &I18n, what: &Happened) -> Option<(String, Option<CueId>)> {
    Some(match what {
        Happened::Operator(command) => match &**command {
            Command::Go { .. } => ("GO".to_owned(), None),
            Command::Standby(cue) => (tr.t("report-standby"), Some(*cue)),
            Command::StandbyNext => (tr.t("report-next"), None),
            Command::StandbyPrevious => (tr.t("report-previous"), None),
            Command::FadeStopAll => (tr.t("fade-stop"), None),
            Command::Panic => (tr.t("panic"), None),
            Command::Black => (tr.t("screen-black"), None),
            Command::StopCue(cue) => (tr.t("report-stop-cue"), Some(*cue)),
            Command::Press(cue) => (tr.t("report-press"), Some(*cue)),
            Command::PauseCue(cue) => (tr.t("report-pause-cue"), Some(*cue)),
            Command::ResumeCue(cue) => (tr.t("report-resume-cue"), Some(*cue)),
            Command::PauseAll => (tr.t("pause-all"), None),
            Command::ResumeAll => (tr.t("resume-all"), None),
            Command::NextIn(cue) => (tr.t("report-next-in"), Some(*cue)),
            Command::LeaveLoop(cue) => (tr.t("report-leave"), Some(*cue)),
            Command::Repeat { cue, on } => {
                let what = if *on {
                    "report-repeat"
                } else {
                    "report-repeat-off"
                };
                (tr.t(what), Some(*cue))
            }
            Command::AcceptTimes => (tr.t("times-accept"), None),
            Command::CancelTime(cue) => (tr.t("report-cancel-time"), Some(*cue)),
            Command::RestoreTime(cue) => (tr.t("report-restore-time"), Some(*cue)),
            // Not possible in Show.
            Command::Play(_)
            | Command::Seek { .. }
            | Command::SetMode(_)
            | Command::Edit(_)
            | Command::Undo
            | Command::Redo => return None,
        },
        Happened::Starts(cue) => (tr.t("report-starts"), Some(*cue)),
        Happened::Fades(cue) => (tr.t("report-fades"), Some(*cue)),
        Happened::Stops(cue) => (tr.t("report-stops"), Some(*cue)),
        Happened::Enters(cue) => (tr.t("report-enters"), Some(*cue)),
        Happened::EntersNow(cue) => (tr.t("report-enters-now"), Some(*cue)),
        Happened::Ends(cue) => (tr.t("report-ends"), Some(*cue)),
        Happened::Shows(cue) => (tr.t("report-shows"), Some(*cue)),
        Happened::Dark => (tr.t("report-dark"), None),
        Happened::Sends(cue) => (tr.t("report-sends"), Some(*cue)),
    })
}
