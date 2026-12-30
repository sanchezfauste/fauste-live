//! The cue list as a page that prints, or as a table (R137, R138).

use fl_model::{Cue, CueKind, Row, StillCue, StopCue, Then};

use super::screen::{Request, Screen};
use super::widgets;

/// What it is saved as.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Form {
    Page,
    Table,
}

enum Line {
    /// A scene or a page of the panel, and how deep it is.
    Title(String, usize),
    Cue(bool, Vec<String>),
}

const STYLE: &str = "@page{size:A4 landscape;margin:12mm}\
body{font:10pt sans-serif;color:#000;background:#fff;margin:1em}\
h1{font-size:16pt;margin:0}p{margin:.2em 0 1em}\
table{border-collapse:collapse;width:100%}thead{display:table-header-group}\
tr{break-inside:avoid}\
th,td{border:1px solid #999;padding:3px 6px;text-align:left;vertical-align:top;overflow-wrap:anywhere}\
th{text-transform:uppercase}\
.title td{background:#ddd;font-weight:bold;break-after:avoid}\
\
.off{color:#666}\
.notes,td:nth-child(7){white-space:pre-line}";

impl Screen {
    /// Asks where to save it.
    pub(super) fn save_sheet(&mut self, form: Form) {
        let (text, extension) = match form {
            Form::Page => (self.page_of_cues(), "html"),
            Form::Table => (self.table_of_cues(), "csv"),
        };
        self.ask(Request::SaveSheet { text, extension });
    }

    fn sheet_head(&self) -> [String; 8] {
        [
            "column-number",
            "column-cue",
            "column-kind",
            "column-time",
            "column-target",
            "sheet-chain",
            "field-file",
            "field-notes",
        ]
        .map(|key| self.tr.t(key))
    }

    fn sheet_lines(&self) -> Vec<Line> {
        let show = &self.view.show;
        let mut lines: Vec<Line> = show
            .rows()
            .map(|row| match row {
                Row::Scene(scene) => {
                    let title = format!("{} {}", scene.number, scene.name);
                    Line::Title(title.trim().to_owned(), usize::from(scene.depth))
                }
                Row::Cue(cue) => Line::Cue(cue.off, self.sheet_cue(cue, &cue.number)),
            })
            .collect();
        for page in show.pages() {
            let title = format!("{} {page}", self.tr.t("panel-title"));
            lines.push(Line::Title(title.trim().to_owned(), 0));
            for button in show.panel.iter().filter(|button| button.page == page) {
                let row = self.sheet_cue(&button.cue, &button.key);
                lines.push(Line::Cue(button.cue.off, row));
            }
        }
        lines
    }

    fn sheet_cue(&self, cue: &Cue, number: &str) -> Vec<String> {
        let mut around = Vec::new();
        if cue.off {
            around.push(self.tr.t("row-off"));
        }
        if let Some(words) = self.chain_text(cue).map(|chain| chain.words) {
            around.push(words);
        }
        if let Then::Continue { after_ms } | Then::Follow { after_ms } = cue.then
            && after_ms > 0
        {
            around.push(widgets::short_time(after_ms));
        }
        let file = cue.source().and_then(|file| file.file_name());
        vec![
            number.to_owned(),
            cue.name.clone(),
            self.kind_name(&cue.kind),
            self.own_length(cue),
            self.target_text(cue).0,
            around.join(", "),
            // What a text says is all that there is to know of it.
            match &cue.kind {
                CueKind::Still(StillCue {
                    file: None,
                    text: Some(words),
                    ..
                }) => format!("“{}”", words.text),
                _ => file
                    .map(|name| name.to_string_lossy().into_owned())
                    .unwrap_or_default(),
            },
            cue.notes.clone(),
        ]
    }

    /// How long it is, whatever sounds now.
    fn own_length(&self, cue: &Cue) -> String {
        match &cue.kind {
            CueKind::Audio(_) => match self.view.span(cue.id) {
                Some((from, to)) => widgets::time(to - from),
                None => String::new(),
            },
            CueKind::Fade(fade) => widgets::short_time(fade.duration_ms),
            CueKind::Stop(StopCue { fade_ms: 0, .. }) => self.tr.t("time-cut"),
            CueKind::Stop(stop) => widgets::short_time(stop.fade_ms),
            CueKind::Wait(wait) => widgets::short_time(wait.duration_ms),
            _ => String::new(),
        }
    }

    fn page_of_cues(&self) -> String {
        let language = safe(self.tr.language());
        let name = match self.view.show.name.as_str() {
            "" => self.tr.t("show-unnamed"),
            name => name.to_owned(),
        };
        let name = safe(&name);
        let mut page = format!(
            "<!DOCTYPE html>\n<html lang=\"{language}\"><head><meta charset=\"utf-8\">\
             <title>{name}</title><style>{STYLE}</style></head><body>\n\
             <h1>{name}</h1><p>{}</p>\n<table><thead><tr>",
            safe(&widgets::day())
        );
        for text in self.sheet_head() {
            page.push_str(&format!("<th>{}</th>", safe(&text)));
        }
        page.push_str("</tr></thead><tbody>\n");
        for line in self.sheet_lines() {
            match line {
                Line::Title(title, depth) => page.push_str(&format!(
                    "<tr class=\"title\"><td colspan=\"8\" style=\"padding-left:{}em\">{}</td></tr>\n",
                    depth + 1,
                    safe(&title)
                )),
                Line::Cue(off, fields) => {
                    page.push_str(if off { "<tr class=\"off\">" } else { "<tr>" });
                    for (n, field) in fields.iter().enumerate() {
                        let class = if n == 7 { " class=\"notes\"" } else { "" };
                        page.push_str(&format!("<td{class}>{}</td>", safe(field)));
                    }
                    page.push_str("</tr>\n");
                }
            }
        }
        page.push_str("</tbody></table></body></html>\n");
        page
    }

    fn table_of_cues(&self) -> String {
        // The mark that tells spreadsheets which letters these are.
        let mut table = "\u{feff}".to_owned();
        table.push_str(&fl_store::table_row(&self.sheet_head()));
        for line in self.sheet_lines() {
            table.push_str(&match line {
                Line::Title(title, _) => {
                    let mut row = vec![String::new(); 8];
                    row.splice(1..2, [title]);
                    fl_store::table_row(&row)
                }
                Line::Cue(_, row) => fl_store::table_row(&row),
            });
        }
        table
    }
}

/// What a show says is a text, and never a part of the page.
fn safe(text: &str) -> String {
    let mut safe = String::with_capacity(text.len());
    for letter in text.chars() {
        match letter {
            '&' => safe.push_str("&amp;"),
            '<' => safe.push_str("&lt;"),
            '>' => safe.push_str("&gt;"),
            '"' => safe.push_str("&quot;"),
            '\'' => safe.push_str("&#39;"),
            letter => safe.push(letter),
        }
    }
    safe
}
