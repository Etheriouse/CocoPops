use std::sync::{Arc, Mutex};

use raylib::{RaylibHandle, RaylibThread, drawing::RaylibDraw, ffi::Color};

use crate::game::Game;

pub struct Renderer {
    game: Option<Arc<Mutex<Game>>>,
}

impl Renderer {
    pub fn new() -> Self {
        Self { game: None }
    }

    pub fn set_game(&mut self, game: Arc<Mutex<Game>>) {
        self.game = Some(game);
    }

    pub fn render<'a>(&self, (handle, thread): (&mut RaylibHandle, &RaylibThread)) {
        let mut buffer = (*handle).begin_drawing(thread);

        buffer.clear_background(Color::WHEAT);
    }
}
