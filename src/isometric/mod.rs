
use core::panic;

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

#[derive(Clone, Copy, PartialEq)]
pub struct Vector {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vector {
    pub fn zero() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        }
    }

    pub fn one(x: f32) -> Self {
        Self { x, y: 0.0, z: 0.0 }
    }

    pub fn two(x: f32, y: f32) -> Self {
        Self { x, y, z: 0.0 }
    }

    pub fn three(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }
}

impl Vector {
    pub fn norm(&self) -> f32 {
        (self.x * self.x + self.y * self.y + self.z * self.z).sqrt()
    }

    pub fn normalize(&mut self) {
        if self.x == 0.0 && self.y == 0.0 && self.z == 0.0 {
            panic!("Cannot normalize a zero vector")
        }
        let norm = self.norm();
        self.x /= norm;
        self.y /= norm;
        self.z /= norm;
    }

    pub fn add(&mut self, v: &Vector) -> &mut Self {
        self.x += v.x;
        self.y += v.y;
        self.z += v.z;
        self
    }

    pub fn mul(&mut self, v: &Vector) -> &mut Self {
        self.x *= v.x;
        self.y *= v.y;
        self.z *= v.z;
        self
    }

    pub fn scalaire(&mut self, lambda: f32) -> &mut Self {
        self.x *= lambda;
        self.y *= lambda;
        self.z *= lambda;
        self
    }
}
