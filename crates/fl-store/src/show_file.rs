//! One show, one JSON file (S1 to S5).

use std::fmt;
use std::io;
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;

use fl_model::{Cue, CueKind, Scene, Show};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::atomic::{self, backup_path, free_sibling};
use crate::paths::{is_id, new_id};

/// Raised by a change that older versions cannot read.
const SCHEMA: u64 = 1;

/// A show and the id that ties it to its patch on each computer.
#[derive(Debug, Clone, PartialEq)]
pub struct ShowDoc {
    pub id: String,
    pub show: Show,
}

impl ShowDoc {
    pub fn new(show: Show) -> Self {
        Self { id: new_id(), show }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Opened {
    pub doc: ShowDoc,
    /// Values that took their default.
    pub warnings: Vec<String>,
    /// The file is damaged and this is an earlier version, 1 being the
    /// newest.
    pub backup: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OpenError {
    Missing,
    /// Made by a newer version of the application.
    TooNew(u64),
    Damaged(String),
    Io(String),
}

impl fmt::Display for OpenError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Missing => f.write_str("the file does not exist"),
            Self::TooNew(version) => write!(f, "a newer version made it (format {version})"),
            Self::Damaged(why) => write!(f, "it is damaged: {why}"),
            Self::Io(why) => write!(f, "it cannot be read: {why}"),
        }
    }
}

impl std::error::Error for OpenError {}

#[derive(Serialize)]
struct Written<'a> {
    schema_version: u64,
    id: &'a str,
    show: Show,
}

/// Opens a show. A damaged file is copied aside, and the newest good one of
/// its `backups` takes its place.
pub fn load_show(path: &Path, backups: u32) -> Result<Opened, OpenError> {
    let damaged = match load_one(path) {
        Ok((doc, warnings)) => {
            return Ok(Opened {
                doc,
                warnings,
                backup: None,
            });
        }
        // Without its file, a show may still have its backups.
        Err(error @ (OpenError::Damaged(_) | OpenError::Missing)) => error,
        Err(error) => return Err(error),
    };
    for n in 1..=backups {
        // Its files are relative to the same folder.
        if let Ok((doc, warnings)) = load_one(&backup_path(path, n)) {
            if damaged != OpenError::Missing {
                let aside = free_sibling(path, "damaged");
                if let Err(error) = std::fs::copy(path, &aside) {
                    tracing::warn!(%error, "the damaged file could not be kept aside");
                }
            }
            return Ok(Opened {
                doc,
                warnings,
                backup: Some(n),
            });
        }
    }
    Err(damaged)
}

fn load_one(path: &Path) -> Result<(ShowDoc, Vec<String>), OpenError> {
    let bytes = atomic::read(path).map_err(|error| match error.kind() {
        io::ErrorKind::NotFound => OpenError::Missing,
        _ => OpenError::Io(error.to_string()),
    })?;
    read_show(&bytes, path.parent().unwrap_or(Path::new("")))
}

/// The show in the bytes of a file of `folder`, and the values that took their
/// default.
pub fn read_show(bytes: &[u8], folder: &Path) -> Result<(ShowDoc, Vec<String>), OpenError> {
    let damaged = |error: serde_json::Error| OpenError::Damaged(error.to_string());
    let mut file: Value = serde_json::from_slice(bytes).map_err(damaged)?;
    let version = file.get("schema_version").and_then(Value::as_u64);
    match version {
        Some(version) if version > SCHEMA => return Err(OpenError::TooNew(version)),
        Some(_) => {}
        None => return Err(OpenError::Damaged("it is not a show".to_owned())),
    }
    let mut warnings = Vec::new();
    let mut show = file.get_mut("show").map(Value::take).unwrap_or_default();
    let show = Show::deserialize(&show).or_else(|_| {
        repair(&mut show, &mut warnings);
        Show::deserialize(&show)
    });
    let mut show = show.map_err(damaged)?;
    show.check().map_err(OpenError::Damaged)?;
    show.tidy_scenes();
    change_files(&mut show, |file| folder.join(file));
    let id = file.get("id").and_then(Value::as_str);
    let id = id.filter(|id| is_id(id)).map_or_else(new_id, str::to_owned);
    Ok((ShowDoc { id, show }, warnings))
}

/// Gives their default to the values of a cue that only inform. The others
/// say what sounds: a show that lacks them is damaged, and is not guessed.
fn repair(show: &mut Value, warnings: &mut Vec<String>) {
    repair_scenes(show, warnings);
    let Some(Value::Array(cues)) = show.get_mut("cues") else {
        return;
    };
    for (index, cue) in cues.iter_mut().enumerate() {
        let Value::Object(cue) = cue else { continue };
        for field in ["number", "name", "notes"] {
            if !cue.get(field).is_some_and(Value::is_string) {
                warnings.push(format!("cue {}: {field} was damaged", index + 1));
                cue.insert(field.to_owned(), "".into());
            }
        }
        let colour = cue.get("colour").cloned().unwrap_or_default();
        if serde_json::from_value::<Option<fl_model::Colour>>(colour).is_err() {
            warnings.push(format!("cue {}: colour was damaged", index + 1));
            cue.insert("colour".to_owned(), Value::Null);
        }
    }
}

/// A scene only informs. The good ones stay.
fn repair_scenes(show: &mut Value, warnings: &mut Vec<String>) {
    let Some(scenes) = show.get_mut("scenes") else {
        return;
    };
    let Value::Array(all) = scenes else {
        warnings.push("the scenes were damaged".to_owned());
        *scenes = Value::Array(Vec::new());
        return;
    };
    let mut n = 0;
    all.retain(|scene| {
        n += 1;
        let good = Scene::deserialize(scene).is_ok();
        if !good {
            warnings.push(format!("scene {n} was damaged"));
        }
        good
    });
}

pub fn save_show(path: &Path, doc: &ShowDoc, backups: u32) -> io::Result<()> {
    atomic::write(path, &to_bytes(path, doc)?, backups)
}

fn to_bytes(path: &Path, doc: &ShowDoc) -> io::Result<Vec<u8>> {
    let folder = path.parent().unwrap_or(Path::new(""));
    let mut show = doc.show.clone();
    change_files(&mut show, |file| relative(file, folder));
    let written = Written {
        schema_version: SCHEMA,
        id: &doc.id,
        show,
    };
    Ok(serde_json::to_vec_pretty(&written)?)
}

/// The path from the folder of the show, with `/` on every system, so that a
/// copied folder still works (S2). Other files keep their whole path.
fn relative(file: &Path, folder: &Path) -> PathBuf {
    let Ok(inside) = file.strip_prefix(folder) else {
        return file.to_path_buf();
    };
    let plain = |part: Component<'_>| match part {
        Component::Normal(part) => part.to_str().map(str::to_owned),
        _ => None,
    };
    match inside.components().map(plain).collect::<Option<Vec<_>>>() {
        Some(parts) => parts.join("/").into(),
        None => inside.to_path_buf(),
    }
}

pub(crate) fn change_files(show: &mut Show, change: impl Fn(&Path) -> PathBuf) {
    for cue in show.all_cues_mut() {
        let Some(new) = cue.file().map(|file| change(file)) else {
            continue;
        };
        let mut changed: Cue = Cue::clone(cue);
        if let CueKind::Audio(audio) = &mut changed.kind {
            audio.file = new;
        }
        *cue = Arc::new(changed);
    }
}
