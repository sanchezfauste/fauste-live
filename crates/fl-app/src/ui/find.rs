//! Finds a cue by what is written of it (R113).

use egui::{Key, Ui};
use egui_phosphor::regular as icon;
use fl_model::{Cue, CueId, Row, SceneId};
use icu_normalizer::DecomposingNormalizerBorrowed;

use super::controls::named;
use super::screen::{Page, Screen, Selected};

#[derive(Default)]
pub(super) struct Find {
    text: String,
    /// It takes the focus when it opens.
    focus: bool,
}

/// Without capitals and accents, so that it is found as it is typed.
fn plain(text: &str) -> String {
    let apart = DecomposingNormalizerBorrowed::new_nfkd().normalize(text);
    let letters = apart
        .chars()
        .filter(|c| !('\u{300}'..='\u{36f}').contains(c));
    letters
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'ł' => 'l',
            'ø' => 'o',
            'đ' => 'd',
            c => c,
        })
        .collect()
}

impl Screen {
    pub(super) fn open_find(&mut self) {
        self.page = Page::List;
        let text = self.find.take().map(|find| find.text);
        self.find = Some(Find {
            text: text.unwrap_or_default(),
            focus: true,
        });
        // On a small screen, or a narrow one, the list may not be seen.
        self.details = false;
    }

    pub(super) fn find_item(&mut self, ui: &mut Ui) {
        if ui.button(self.tr.t("menu-find")).clicked() {
            self.open_find();
        }
    }

    /// Every row and every button that has it.
    fn found(&self, text: &str) -> Vec<Selected> {
        let text = plain(text.trim());
        if text.is_empty() {
            return Vec::new();
        }
        let has = |parts: &[&str]| parts.iter().any(|part| plain(part).contains(&text));
        let of_cue = |cue: &Cue| {
            let file = cue.source().and_then(|file| file.file_name());
            let file = file.map(|name| name.to_string_lossy().into_owned());
            has(&[
                &cue.number,
                &cue.name,
                &cue.notes,
                &file.unwrap_or_default(),
            ])
        };
        let show = &self.view.show;
        let rows = show.rows().filter_map(|row| match row {
            Row::Cue(cue) => of_cue(cue).then_some(Selected::Cue(cue.id)),
            Row::Scene(scene) => {
                has(&[&scene.number, &scene.name]).then_some(Selected::Scene(scene.id))
            }
        });
        let buttons = show.panel.iter().filter(|button| of_cue(&button.cue));
        rows.chain(buttons.map(|button| Selected::Cue(button.cue.id)))
            .collect()
    }

    /// Over the list, while it is open.
    pub(super) fn find_bar(&mut self, ui: &mut Ui) {
        let Some(Find { mut text, focus }) = self.find.take() else {
            return;
        };
        let found = self.found(&text);
        let at = self
            .selected
            .and_then(|now| found.iter().position(|one| *one == now));
        // `Some(true)`: the one before.
        let (mut step, mut stays) = (None, true);
        let frame = egui::Frame::new().inner_margin(egui::Margin::symmetric(10, 6));
        frame.show(ui, |ui| {
            ui.spacing_mut().item_spacing = egui::vec2(6.0, 4.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let close = ui.button(icon::X);
                named(&close, &self.tr.t("find-close"));
                stays = !close.clicked();
                for (sign, key, back) in [
                    (icon::ARROW_DOWN, "find-next", false),
                    (icon::ARROW_UP, "find-previous", true),
                ] {
                    let button = ui.add_enabled(!found.is_empty(), egui::Button::new(sign));
                    named(&button, &self.tr.t(key));
                    if button.clicked() {
                        step = Some(back);
                    }
                }
                let says = match (at, text.trim()) {
                    (_, "") => String::new(),
                    (Some(at), _) => format!("{}/{}", at + 1, found.len()),
                    (None, _) => self.tr.tn("find-count", found.len()),
                };
                ui.label(says);
                let hint = self.tr.t("find-hint");
                let field = egui::TextEdit::singleline(&mut text)
                    .id(egui::Id::unique("find"))
                    .hint_text(hint.as_str())
                    .desired_width(f32::INFINITY);
                let field = ui.add(field);
                field.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, &hint));
                if focus {
                    field.request_focus();
                }
                let (enter, shift) = ui.input(|i| (i.key_pressed(Key::Enter), i.modifiers.shift));
                if field.lost_focus() && enter {
                    step = Some(shift);
                    // To go on with the next one.
                    field.request_focus();
                }
            });
        });
        if stays {
            self.find = Some(Find { text, focus: false });
        }
        if let Some(back) = step {
            let next = match (at, back) {
                (None, false) => Some(0),
                (None, true) => found.len().checked_sub(1),
                (Some(at), false) => Some((at + 1) % found.len()),
                (Some(at), true) => Some(at.checked_sub(1).unwrap_or(found.len() - 1)),
            };
            if let Some(found) = next.and_then(|next| found.get(next)) {
                self.show_found(ui, *found);
            }
        }
    }

    fn show_found(&mut self, ui: &Ui, found: Selected) {
        match found {
            Selected::Cue(cue) if self.view.show.button(cue).is_some() => {
                self.see_button(cue);
                self.select(ui, found);
            }
            Selected::Cue(_) => self.bring(ui, found),
            Selected::Scene(scene) => {
                let holders = self.holders_of_scene(scene);
                self.folded.retain(|scene| !holders.contains(scene));
                self.bring(ui, found);
            }
        }
    }

    fn holders_of_scene(&self, id: SceneId) -> Vec<SceneId> {
        let mut holders: Vec<(u8, SceneId)> = Vec::new();
        for scene in &self.view.show.scenes {
            holders.retain(|(depth, _)| *depth < scene.depth);
            if scene.id == id {
                break;
            }
            holders.push((scene.depth, scene.id));
        }
        holders.into_iter().map(|(_, id)| id).collect()
    }

    /// Opens the panel on the page of a button.
    fn see_button(&mut self, cue: CueId) {
        self.panel = Some(true);
        if let Some(button) = self.view.show.button(cue) {
            self.pages.see(&button.page);
        }
    }
}
