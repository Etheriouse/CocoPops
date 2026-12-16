#[derive(Clone, Copy, PartialEq)]
pub struct Position {
    pub x: f32,
    pub y: f32,
}

impl Position {
    pub fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    pub fn to_cartesien(&mut self) {
        let (x, y) = (self.x, self.y);
        self.x = x / 2.0 + y;
        self.y = y - (x / 2.0);
    }

    pub fn to_isometric(&mut self) {
        let (x, y) = (self.x, self.y);
        self.x = x - y;
        self.y = (x + y) / 2.0;
    }
}
