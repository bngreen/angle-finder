use embassy_sync::{blocking_mutex::raw::ThreadModeRawMutex, mutex::Mutex};

use crate::{angle::Angle, quaternion::Quaternion};

#[derive(Debug, Default)]
pub struct State {
    quaternion: Option<Quaternion>,
    reference: Option<Quaternion>,
}

impl State {
    pub fn tilt(&self) -> Option<(Angle, Angle)> {
        self.quaternion.map(|q| {
            match self.reference {
                Some(r) => q * r.conjugate(),
                None => q,
            }
            .tilt()
        })
    }

    pub fn set_zero(&mut self) {
        self.reference = self.quaternion;
    }
    pub fn set_quaternion(&mut self, q: Quaternion) {
        self.quaternion = Some(q);
    }
}

pub type StateType = Mutex<ThreadModeRawMutex, State>;

pub static STATE: StateType = Mutex::new(State {
    quaternion: None,
    reference: None,
});
