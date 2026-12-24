//! The configuration, which people edit by hand.

use std::io;
use std::path::Path;

use fl_model::Config;
use serde_json::Value;

use crate::atomic;

/// Reads the configuration and says what it could not use. A bad value takes
/// its default and leaves the others as they are (S5).
pub fn load_config(path: &Path) -> (Config, Vec<String>) {
    let mut warnings = Vec::new();
    let user = match atomic::read(path) {
        Ok(bytes) => serde_json::from_slice::<Value>(&bytes).unwrap_or_else(|error| {
            warnings.push(format!("the configuration is damaged: {error}"));
            Value::Null
        }),
        Err(error) => {
            if error.kind() != io::ErrorKind::NotFound {
                warnings.push(format!("the configuration cannot be read: {error}"));
            }
            Value::Null
        }
    };
    let mut all = serde_json::to_value(Config::default()).unwrap_or_default();
    if !user.is_null() {
        let mut others = Vec::new();
        merge(&mut all, &user, "/", &mut others, &mut warnings);
        // What has no simple kind is taken if the whole can be read with it.
        for (at, value) in others {
            let mut with = all.clone();
            if let Some(place) = with.pointer_mut(&at) {
                *place = value;
            }
            if serde_json::from_value::<Config>(with.clone()).is_ok() {
                all = with;
            } else {
                warnings.push(format!("{}: it cannot be used", dotted(&at)));
            }
        }
    }
    let mut config: Config = serde_json::from_value(all).unwrap_or_default();
    let changed = config.clamp();
    warnings.extend(
        changed
            .iter()
            .map(|name| format!("{name}: out of its range")),
    );
    (config, warnings)
}

pub fn save_config(path: &Path, config: &Config) -> io::Result<()> {
    atomic::write(path, &serde_json::to_vec_pretty(config)?, 0)
}

/// A place such as `/go/min_interval_ms`, as people read it.
fn dotted(at: &str) -> String {
    at.trim_start_matches('/').replace('/', ".")
}

/// Takes from `user` every value that `all` has and that is of its kind. Those
/// that are neither texts nor numbers are left in `others`, with their place.
fn merge(
    all: &mut Value,
    user: &Value,
    at: &str,
    others: &mut Vec<(String, Value)>,
    warnings: &mut Vec<String>,
) {
    let (Value::Object(all), Value::Object(user)) = (all, user) else {
        warnings.push(format!("{}: a group of values was expected", dotted(at)));
        return;
    };
    for (key, value) in user {
        let place = format!("{}/{key}", at.trim_end_matches('/'));
        let name = dotted(&place);
        match all.get_mut(key) {
            None => warnings.push(format!("{name}: unknown, ignored")),
            Some(all @ Value::Object(_)) => merge(all, value, &place, others, warnings),
            Some(old @ Value::String(_)) if value.is_string() => *old = value.clone(),
            Some(Value::String(_)) => warnings.push(format!("{name}: a text was expected")),
            Some(Value::Null | Value::Bool(_) | Value::Array(_)) => {
                others.push((place, value.clone()));
            }
            Some(old) => match value.as_u64().map(u32::try_from) {
                Some(Ok(number)) => *old = number.into(),
                Some(Err(_)) => *old = u32::MAX.into(),
                None => warnings.push(format!("{name}: a whole number was expected")),
            },
        }
    }
}
