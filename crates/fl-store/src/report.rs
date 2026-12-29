//! What happened in each show, as a table (I1, I2). A thread of its own
//! writes it, so that nobody waits for the disk.

use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::thread::JoinHandle;

use crossbeam_channel::{Sender, unbounded};

use crate::portable::file_name;

enum Work {
    /// A new report, with its name and its first row.
    Start {
        name: String,
        kept: u32,
        row: Vec<String>,
    },
    Row(Vec<String>),
    End,
}

/// Writes the reports, one at a time.
pub struct Reporter {
    work: Option<Sender<Work>>,
    thread: Option<JoinHandle<()>>,
}

impl Reporter {
    pub fn spawn(folder: PathBuf) -> io::Result<Self> {
        let (work, inbox) = unbounded();
        let thread = std::thread::Builder::new()
            .name("fl-report".to_owned())
            .spawn(move || {
                let mut file = None;
                for work in inbox {
                    let done = match work {
                        Work::Start { name, kept, row } => {
                            file = None;
                            start(&folder, &name, kept).and_then(|mut new| {
                                write(&mut new, &row)?;
                                file = Some(new);
                                Ok(())
                            })
                        }
                        Work::Row(row) => match &mut file {
                            Some(file) => write(file, &row),
                            None => Ok(()),
                        },
                        Work::End => {
                            file = None;
                            Ok(())
                        }
                    };
                    if let Err(error) = done {
                        tracing::error!(%error, "the report of the show is not written");
                    }
                }
            })?;
        Ok(Self {
            work: Some(work),
            thread: Some(thread),
        })
    }

    /// `stamp`: the date and the time as `2026-12-24 20-30-00`. Only the last
    /// `kept` reports stay.
    pub fn start(&self, stamp: &str, show: &str, kept: u32, row: Vec<String>) {
        let name = format!("{stamp} {}", file_name(show, "show"));
        self.send(Work::Start { name, kept, row });
    }

    pub fn row(&self, row: Vec<String>) {
        self.send(Work::Row(row));
    }

    pub fn end(&self) {
        self.send(Work::End);
    }

    fn send(&self, work: Work) {
        if let Some(sender) = &self.work {
            let _ = sender.send(work);
        }
    }
}

/// All that was said is written.
impl Drop for Reporter {
    fn drop(&mut self) {
        self.work = None;
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

fn start(folder: &Path, name: &str, kept: u32) -> io::Result<File> {
    fs::create_dir_all(folder)?;
    let mut n = 1_u32;
    let mut file = loop {
        let path = folder.join(match n {
            1 => format!("{name}.csv"),
            n => format!("{name} ({n}).csv"),
        });
        match File::create_new(path) {
            Ok(file) => break file,
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists && n < 1000 => n += 1,
            Err(error) => return Err(error),
        }
    };
    // The mark that tells spreadsheets which letters these are.
    file.write_all("\u{feff}".as_bytes())?;
    if let Err(error) = forget(folder, kept) {
        tracing::warn!(%error, "old reports stay");
    }
    Ok(file)
}

/// Removes the oldest reports. Other files of the folder are not touched.
fn forget(folder: &Path, kept: u32) -> io::Result<()> {
    let mut reports: Vec<PathBuf> = fs::read_dir(folder)?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| {
            let name = path.file_name().and_then(|name| name.to_str());
            name.is_some_and(is_report)
        })
        .collect();
    // Their names start with the date.
    reports.sort();
    let extra = reports.len().saturating_sub(kept.max(1) as usize);
    for old in reports.iter().take(extra) {
        fs::remove_file(old)?;
    }
    Ok(())
}

fn is_report(name: &str) -> bool {
    let shape = "0000-00-00 00-00-00 ";
    let same = |(c, model): (char, char)| match model {
        '0' => c.is_ascii_digit(),
        model => c == model,
    };
    name.ends_with(".csv")
        && name.chars().count() > shape.len()
        && name.chars().zip(shape.chars()).all(same)
}

/// One row, on the disk before the next one.
fn write(file: &mut File, row: &[String]) -> io::Result<()> {
    file.write_all(table_row(row).as_bytes())?;
    file.sync_data()
}

/// A row of a table that spreadsheets read, with its end.
pub fn table_row(row: &[String]) -> String {
    let fields: Vec<String> = row.iter().map(|text| field(text)).collect();
    format!("{}\r\n", fields.join(","))
}

/// A text as a field of the table. The names of a show are untrusted: one
/// that a spreadsheet would take for a formula is made a text.
fn field(text: &str) -> String {
    let formula = text.starts_with(['=', '+', '-', '@', '\t', '\r']);
    let text = if formula {
        format!("'{text}")
    } else {
        text.to_owned()
    };
    if text.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", text.replace('"', "\"\""))
    } else {
        text
    }
}
