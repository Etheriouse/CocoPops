use std::sync::{Arc, Mutex};

use raylib::{RaylibHandle, RaylibThread};

use crate::{game::Game, interface::renderer::Renderer};

pub struct Window {
    w_width: i32,
    w_height: i32,

    rhandle: RaylibHandle,
    rthread: RaylibThread,

    renderer: Renderer,

    game: Option<Arc<Mutex<Game>>>,
}

impl Window {
    pub fn new(title: &str, w_width: i32, w_height: i32, resizeable: bool) -> Self {
        let (rhandle, rthread) = match resizeable {
            true => raylib::init().resizable().title(title).build(),
            false => raylib::init().title(title).build(),
        };

        Self {
            w_width,
            w_height,
            rhandle,
            rthread,
            renderer: Renderer::new(),
            game: None,
        }
    }

    pub fn set_game(&mut self, game: Arc<Mutex<Game>>) {
        self.renderer.set_game(game.clone());
        self.game = Some(game);
    }

    pub fn should_close(&self) -> bool {
        self.rhandle.window_should_close()
    }

    pub fn set_fps(&mut self, fps: u32) {
        self.rhandle.set_target_fps(fps);
    }

    pub fn event(&mut self) {
        if self.rhandle.is_window_resized() {
            self.w_width = self.rhandle.get_render_width();
            self.w_height = self.rhandle.get_render_height();
        }


        // to tick stystem
        if let Some(game) = &mut self.game {
            game.lock().unwrap().process(0.0); // delta idem
        }
    }

    pub fn render(&mut self) {
        self.renderer.render((&mut self.rhandle, &self.rthread));
    }
}
