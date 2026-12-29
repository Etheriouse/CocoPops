//! Position 2D et conversions entre repères cartésien et isométrique.

/// Point du plan, en cartésien ou en isométrique selon le contexte.
#[derive(Clone, Copy, PartialEq)]
pub struct Position {
    /// Coordonnée horizontale.
    pub x: f32,
    /// Coordonnée verticale.
    pub y: f32,
}

impl Position {
    /// Crée une position à partir de ses coordonnées.
    pub fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    /// Convertit la position, sur place, d'isométrique vers cartésien.
    ///
    /// Inverse de [`Position::to_isometric`].
    pub fn to_cartesien(&mut self) {
        let (x, y) = (self.x, self.y);
        self.x = x / 2.0 + y;
        self.y = y - (x / 2.0);
    }

    /// Convertit la position, sur place, de cartésien vers isométrique.
    ///
    /// Utilise une projection 2:1 (axe vertical divisé par deux).
    pub fn to_isometric(&mut self) {
        let (x, y) = (self.x, self.y);
        self.x = x - y;
        self.y = (x + y) / 2.0;
    }
}