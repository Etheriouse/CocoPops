//! Vecteur 3D et opérations de base.

use core::panic;

/// Vecteur à trois composantes.
#[derive(Clone, Copy, PartialEq)]
pub struct Vector {
    /// Composante X.
    pub x: f32,
    /// Composante Y.
    pub y: f32,
    /// Composante Z.
    pub z: f32,
}

impl Vector {
    /// Crée le vecteur nul.
    pub fn zero() -> Self {
        Self { x: 0.0, y: 0.0, z: 0.0 }
    }

    /// Crée un vecteur à partir d'un tableau `[x, y, z]`.
    pub fn from_arr(arr: &[f32; 3]) -> Self {
        Self { x: arr[0], y: arr[1], z: arr[2] }
    }

    /// Crée le vecteur `(x, 0, 0)`.
    pub fn one(x: f32) -> Self {
        Self { x, y: 0.0, z: 0.0 }
    }

    /// Crée le vecteur `(x, y, 0)`.
    pub fn two(x: f32, y: f32) -> Self {
        Self { x, y, z: 0.0 }
    }

    /// Crée le vecteur `(x, y, z)`.
    pub fn three(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }
}

impl Vector {
    /// Retourne la norme (longueur) du vecteur.
    pub fn norm(&self) -> f32 {
        (self.x * self.x + self.y * self.y + self.z * self.z).sqrt()
    }

    /// Ramène le vecteur à une norme de 1, sur place.
    ///
    /// ## Panics
    ///
    /// Panique si le vecteur est nul.
    pub fn normalize(&mut self) {
        if self.x == 0.0 && self.y == 0.0 && self.z == 0.0 {
            panic!("Cannot normalize a zero vector")
        }
        let norm = self.norm();
        self.x /= norm;
        self.y /= norm;
        self.z /= norm;
    }

    /// Ajoute `v` au vecteur, sur place. Permet de chaîner les appels.
    pub fn add(&mut self, v: &Vector) -> &mut Self {
        self.x += v.x;
        self.y += v.y;
        self.z += v.z;
        self
    }

    /// Multiplie composante par composante par `v`, sur place.
    ///
    /// Ce n'est ni un produit scalaire ni un produit vectoriel.
    pub fn mul(&mut self, v: &Vector) -> &mut Self {
        self.x *= v.x;
        self.y *= v.y;
        self.z *= v.z;
        self
    }

    /// Multiplie chaque composante par `lambda`, sur place.
    pub fn scalaire(&mut self, lambda: f32) -> &mut Self {
        self.x *= lambda;
        self.y *= lambda;
        self.z *= lambda;
        self
    }
}