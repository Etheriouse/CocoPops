use std::sync::{Arc, Mutex};

pub struct Game {
    _player: Option<i32>,
    _map: Option<i32>,
}

impl Game {
    pub fn create() -> Arc<Mutex<Self>> {
        Arc::new(Mutex::new(Self { _player: None, _map: None }))
    }

    pub fn process(&mut self, _delta: f32) {

    }
}