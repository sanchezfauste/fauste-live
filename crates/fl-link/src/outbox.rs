//! What waits for a slow reader.

use std::collections::VecDeque;

use crate::message::{Bye, ToInterface};

/// Messages of each kind that wait for a slow interface. The oldest are lost.
const WAITING: usize = 256;

/// What waits for the interface. Of the show and the state, only the last
/// ones matter (P7).
#[derive(Default)]
pub(crate) struct Outbox {
    first: VecDeque<ToInterface>,
    show: Option<ToInterface>,
    notices: VecDeque<ToInterface>,
    state: Option<ToInterface>,
    /// The state names cues of the show, so it waits for the first one.
    knows_show: bool,
    /// Nothing else is written after this.
    pub bye: Option<Bye>,
    pub ended: bool,
}

impl Outbox {
    pub fn put(&mut self, message: ToInterface) {
        let queue = match message {
            ToInterface::Show(_) => {
                self.show = Some(message);
                self.knows_show = true;
                return;
            }
            ToInterface::State(_) => {
                self.state = Some(message);
                return;
            }
            ToInterface::Bye(bye) => {
                self.bye = Some(bye);
                return;
            }
            ToInterface::Notice(_) => &mut self.notices,
            _ => &mut self.first,
        };
        if queue.len() == WAITING {
            queue.pop_front();
        }
        queue.push_back(message);
    }

    pub fn next(&mut self) -> Option<ToInterface> {
        let first = self.first.pop_front().or_else(|| self.show.take());
        first
            .or_else(|| self.notices.pop_front())
            .or_else(|| self.state.take_if(|_| self.knows_show))
            .or_else(|| self.bye.map(ToInterface::Bye))
    }
}
