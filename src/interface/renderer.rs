use raylib::{RaylibHandle, RaylibThread, drawing::{RaylibDraw, RaylibDrawHandle}, ffi::Color};

pub struct Renderer {

}

impl Renderer {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn render<'a>(&self, (handle, thread): (&mut RaylibHandle, &RaylibThread)) {
        let mut buffer = (*handle).begin_drawing(thread);

        buffer.clear_background(Color::WHEAT);
    }
}