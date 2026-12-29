//! Rendu du jeu avec raylib.

use std::sync::{Arc, Mutex};

use raylib::{RaylibHandle, RaylibThread, drawing::RaylibDraw, ffi::Color};

use crate::game::Game;

/// Moteur de rendu : dessine l'état du [`Game`] dans la fenêtre raylib.
///
/// Il est créé sans jeu ; on lui en associe un avec
/// [`Renderer::set_game`].
pub struct Renderer {
    /// Jeu à afficher, partagé avec la fenêtre.
    /// `None` tant qu'aucun jeu n'est associé.
    game: Option<Arc<Mutex<Game>>>,
}

impl Renderer {
    
    /// Crée un moteur de rendu sans jeu associé.
    pub fn new() -> Self {
        Self { game: None }
    }

    /// Associe le jeu à afficher. Remplace le précédent s'il y en avait un.
    pub fn set_game(&mut self, game: Arc<Mutex<Game>>) {
        self.game = Some(game);
    }

    /// Dessine une image dans la fenêtre.
    ///
    /// ## Arguments
    ///
    /// * `(handle, thread)` - le contexte raylib et son jeton de thread
    ///
    /// L'image est affichée à la fin de la fonction, quand le contexte
    /// de dessin est détruit.
    pub fn render(&self, (handle, thread): (&mut RaylibHandle, &RaylibThread)) {
        let mut buffer = handle.begin_drawing(thread);

        buffer.clear_background(Color::WHEAT);
    }
}
