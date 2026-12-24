//! The MIDI inputs of the computer.

/// An input. The same name with another id was unplugged and plugged again.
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

/// Those of the system.
pub struct SystemInputs;

#[cfg(not(target_os = "android"))]
impl Inputs for SystemInputs {
    fn ports(&mut self) -> Vec<Port> {
        // One that fails has no inputs: it is asked again later.
        let Ok(input) = midir::MidiInput::new("Fauste Live") else {
            return Vec::new();
        };
        let ports = input.ports();
        let port = |port: &midir::MidiInputPort| {
            Some(Port {
                id: port.id(),
                name: input.port_name(port).ok()?,
            })
        };
        ports.iter().filter_map(port).collect()
    }

    fn open(
        &mut self,
        port: &Port,
        mut heard: OnMessage,
    ) -> Result<Box<dyn std::any::Any>, String> {
        let mut input = midir::MidiInput::new("Fauste Live").map_err(|e| e.to_string())?;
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
