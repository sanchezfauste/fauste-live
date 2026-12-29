//! The MIDI outputs of the computer.

use crate::Port;

/// Sends a message, or says why it cannot.
pub type SendBytes = Box<dyn FnMut(&[u8]) -> Result<(), String>>;

/// Each call may hang, so none is made from a thread that others wait for.
pub trait Outputs: Send + Sync {
    /// Their names are the same after a restart.
    fn ports(&self) -> Vec<Port>;
    /// It is used only in the thread that opens it.
    fn open(&self, port: &Port) -> Result<SendBytes, String>;
}

/// Those of the system.
pub struct SystemOutputs;

/// Without the numbers that the system gives it each time: `Desk:MIDI 20:0`.
#[cfg(not(target_os = "android"))]
fn steady(name: &str) -> &str {
    let is_number = |text: &str| !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit());
    match name.rsplit_once(' ') {
        Some((before, numbers))
            if numbers
                .split_once(':')
                .is_some_and(|(client, port)| is_number(client) && is_number(port)) =>
        {
            before
        }
        _ => name,
    }
}

#[cfg(not(target_os = "android"))]
impl Outputs for SystemOutputs {
    fn ports(&self) -> Vec<Port> {
        // One that fails has no outputs: it is asked again later.
        let Ok(output) = midir::MidiOutput::new(crate::inputs::CLIENT) else {
            return Vec::new();
        };
        let port = |port: &midir::MidiOutputPort| {
            let name = output.port_name(port).ok()?;
            (!crate::inputs::is_own(&name)).then(|| Port {
                id: port.id(),
                name: steady(&name).to_owned(),
            })
        };
        output.ports().iter().filter_map(port).collect()
    }

    fn open(&self, port: &Port) -> Result<SendBytes, String> {
        let output = midir::MidiOutput::new(crate::inputs::CLIENT).map_err(|e| e.to_string())?;
        let found = output.find_port_by_id(&port.id).ok_or("it is gone")?;
        let connection = output.connect(&found, "Messages");
        let mut connection = connection.map_err(|e| e.to_string())?;
        Ok(Box::new(move |bytes| {
            connection.send(bytes).map_err(|e| e.to_string())
        }))
    }
}

#[cfg(target_os = "android")]
impl Outputs for SystemOutputs {
    fn ports(&self) -> Vec<Port> {
        Vec::new()
    }

    fn open(&self, _: &Port) -> Result<SendBytes, String> {
        Err("there is no MIDI here".to_owned())
    }
}

#[cfg(all(test, not(target_os = "android")))]
mod tests {
    use super::steady;

    #[test]
    fn r135_a_name_is_the_same_after_a_restart() {
        assert_eq!(steady("Desk:Desk MIDI 1 20:0"), "Desk:Desk MIDI 1");
        assert_eq!(steady("Desk 2"), "Desk 2");
        assert_eq!(steady("Desk 2:"), "Desk 2:");
        assert_eq!(steady("Desk"), "Desk");
    }
}
