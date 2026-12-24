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
        merge(&mut all, &user, "", &mut warnings);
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

/// Takes from `user` every value that `all` has and that is of its kind.
fn merge(all: &mut Value, user: &Value, at: &str, warnings: &mut Vec<String>) {
    let (Value::Object(all), Value::Object(user)) = (all, user) else {
        warnings.push(format!("{at}: a group of values was expected"));
        return;
    };
    for (key, value) in user {
        let name = if at.is_empty() {
            key.clone()
        } else {
            format!("{at}.{key}")
        };
        match all.get_mut(key) {
            None => warnings.push(format!("{name}: unknown, ignored")),
            Some(place @ Value::Object(_)) => merge(place, value, &name, warnings),
            Some(place @ Value::String(_)) if value.is_string() => *place = value.clone(),
            Some(Value::String(_)) => warnings.push(format!("{name}: a text was expected")),
            Some(place) => match value.as_u64().map(u32::try_from) {
                Some(Ok(number)) => *place = number.into(),
                Some(Err(_)) => *place = u32::MAX.into(),
                None => warnings.push(format!("{name}: a whole number was expected")),
            },
        }
    }
}
