//! Who made it, and under which licences. `NOTICE` asks for the attribution
//! and its link to stay here.

use std::path::{Path, PathBuf};

use egui::{RichText, Ui};

use super::screen::{Request, Screen};
use super::{theme, widgets};

pub const ATTRIBUTION: &str = "Fauste Live by Marc Sánchez Fauste";
pub const HOME: &str = "https://github.com/sanchezfauste/fauste-live";
const FAMILY: [(&str, &str); 3] = [
    (
        "Fauste Player",
        "https://github.com/sanchezfauste/fauste-player",
    ),
    (
        "Fauste Keys",
        "https://github.com/sanchezfauste/fauste-keys",
    ),
    (
        "Fauste Core",
        "https://github.com/sanchezfauste/fauste-core",
    ),
];
const NOTICES: [(&str, &str); 3] = [
    ("Fauste Live", include_str!("../../../../NOTICE")),
    ("Inter", include_str!("../../assets/fonts/OFL.txt")),
    (
        "Phosphor",
        include_str!("../../assets/fonts/Phosphor-MIT.txt"),
    ),
];

/// Where the package of `program` left the notices of the libraries.
pub fn find_notices(program: &Path) -> Option<PathBuf> {
    let folder = program.parent()?;
    [
        // The archives, and Windows.
        "licenses",
        // Linux.
        "../share/doc/fauste-live",
        // macOS.
        "../Resources/licenses",
    ]
    .into_iter()
    .map(|place| folder.join(place).join("THIRD-PARTY.html"))
    .find(|file| file.is_file())
}

impl Screen {
    pub(super) fn about(&mut self, ui: &mut Ui) {
        self.page_title(ui, "Fauste Live");
        let version = env!("CARGO_PKG_VERSION");
        ui.label(self.tr.ta("about-version", &[("version", version)]));
        ui.add_space(6.0);
        ui.label(RichText::new(ATTRIBUTION).font(theme::semibold(15.0)));
        ui.hyperlink(HOME);
        ui.add_space(6.0);
        widgets::note(ui, &self.tr.t("about-licence"));
        widgets::note(ui, &self.tr.t("about-warranty"));
        widgets::note(ui, &self.tr.t("about-ai"));
        widgets::subheading(ui, &self.tr.t("about-family"));
        for (name, link) in FAMILY {
            ui.hyperlink_to(name, link);
        }
        widgets::subheading(ui, &self.tr.t("about-notices"));
        if let Some(notices) = &self.library_notices {
            let notices = notices.clone();
            if ui.button(self.tr.t("about-libraries")).clicked() {
                self.ask(Request::OpenNotices(notices));
            }
        }
        for (name, text) in NOTICES {
            egui::CollapsingHeader::new(name).show(ui, |ui| {
                ui.label(RichText::new(text).font(theme::font(12.0)));
            });
        }
    }
}
