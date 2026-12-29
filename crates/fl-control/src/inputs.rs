//! The MIDI inputs of the computer.

/// An input or an output. The same name with another id was unplugged and plugged again.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Port {
    pub id: String,
    pub name: String,
}

pub type OnMessage = Box<dyn FnMut(&[u8]) + Send>;

pub trait Inputs: Send {
    fn ports(&mut self) -> Vec<Port>;
    /// It is heard until what it returns is dropped.
    fn open(&mut self, port: &Port, heard: OnMessage) -> Result<Box<dyn std::any::Any>, String>;
}

/// What the system calls this application.
#[cfg(not(target_os = "android"))]
pub(crate) const CLIENT: &str = "Fauste Live";

/// Whether a port is of this application, which hears nothing that it says
/// (R134).
#[cfg(not(target_os = "android"))]
pub(crate) fn is_own(name: &str) -> bool {
    name.starts_with("Fauste Live:")
}

/// Those of the system.
pub struct SystemInputs;

#[cfg(not(target_os = "android"))]
impl Inputs for SystemInputs {
    fn ports(&mut self) -> Vec<Port> {
        // One that fails has no inputs: it is asked again later.
        let Ok(input) = midir::MidiInput::new(CLIENT) else {
            return Vec::new();
        };
        let ports = input.ports();
        let port = |port: &midir::MidiInputPort| {
            Some(Port {
                id: port.id(),
                name: input.port_name(port).ok()?,
            })
        };
        let ports = ports.iter().filter_map(port);
        ports.filter(|port| !is_own(&port.name)).collect()
    }

    fn open(
        &mut self,
        port: &Port,
        mut heard: OnMessage,
    ) -> Result<Box<dyn std::any::Any>, String> {
        let mut input = midir::MidiInput::new(CLIENT).map_err(|e| e.to_string())?;
        // Clocks and the like, which come without end.
        input.ignore(midir::Ignore::All);
        let found = input.find_port_by_id(&port.id).ok_or("it is gone")?;
        let on_message = move |_: u64, message: &[u8], (): &mut ()| heard(message);
        let connection = input.connect(&found, "Control", on_message, ());
        Ok(Box::new(connection.map_err(|e| e.to_string())?))
    }
}

#[cfg(target_os = "android")]
impl Inputs for SystemInputs {
    fn ports(&mut self) -> Vec<Port> {
        Vec::new()
    }

    fn open(&mut self, _: &Port, _: OnMessage) -> Result<Box<dyn std::any::Any>, String> {
        Err("there is no MIDI here".to_owned())
    }
}
