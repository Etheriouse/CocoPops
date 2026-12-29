//! Gestion de la fenêtre du jeu : création avec raylib, événements,
//! cadence de la logique et rendu.

use std::{
    sync::{Arc, Mutex}, time::{Duration, Instant},
};

use raylib::{RaylibHandle, RaylibThread};

use crate::{game::Game, interface::renderer::Renderer};

/// Nombre de ticks de logique visé par seconde (*ticks per second*).
const TPS: f32 = 20.0;
/// Durée minimale entre deux ticks, en secondes.
const TICK_TIME: f32 = 1.0 / TPS;

/// Fenêtre principale de l'application.
///
/// Elle possède le contexte raylib et le [`Renderer`], et fait avancer
/// le [`Game`] qui lui est associé avec [`Window::set_game`].
pub struct Window {
    /// Largeur de la fenêtre, en pixels.
    w_width: i32,
    /// Hauteur de la fenêtre, en pixels.
    w_height: i32,

    /// Handle raylib : entrées, état de la fenêtre et dessin.
    rhandle: RaylibHandle,
    /// Jeton du thread raylib, nécessaire pour dessiner.
    rthread: RaylibThread,

    /// Moteur de rendu du jeu.
    renderer: Renderer,

    /// Jeu partagé, `None` tant que [`Window::set_game`] n'a pas été appelée.
    game: Option<Arc<Mutex<Game>>>,
    /// Instant du dernier tick de logique.
    last: Instant,
}

impl Window {
    /// Crée et ouvre une nouvelle fenêtre.
    ///
    /// # Arguments
    ///
    /// * `title` - titre de la fenêtre
    /// * `w_width` - largeur en pixels
    /// * `w_height` - hauteur en pixels
    /// * `resizeable` - `true` pour permettre le redimensionnement
    pub fn new(title: &str, w_width: i32, w_height: i32, resizeable: bool) -> Self {
        let (rhandle, rthread) = match resizeable {
            true => raylib::init().size(w_width, w_height).resizable().title(title).build(),
            false => raylib::init().size(w_width, w_height).title(title).build(),
        };

        Self {
            w_width,
            w_height,
            rhandle,
            rthread,
            renderer: Renderer::new(),
            game: None,
            last: Instant::now(),
        }
    }

    /// Associe un jeu à la fenêtre et à son moteur de rendu.
    pub fn set_game(&mut self, game: Arc<Mutex<Game>>) {
        self.renderer.set_game(game.clone());
        self.game = Some(game);
    }

    /// Indique si la fermeture de la fenêtre a été demandée.
    pub fn should_close(&self) -> bool {
        self.rhandle.window_should_close()
    }

    /// Définit le nombre maximal d'images par seconde.
    pub fn set_fps(&mut self, fps: u32) {
        self.rhandle.set_target_fps(fps);
    }

    /// Traite les événements de la fenêtre et fait avancer le jeu.
    ///
    /// À appeler à chaque tour de la boucle principale.
    ///
    /// ## Panics
    ///
    /// Panique si le mutex du jeu est empoisonné.
    pub fn event(&mut self) {
        // Mise à jour des dimensions après un redimensionnement
        if self.rhandle.is_window_resized() {
            self.w_width = self.rhandle.get_render_width();
            self.w_height = self.rhandle.get_render_height();
        }

        // Temps écoulé depuis le dernier tick
        let mut delta = self.last.elapsed().as_secs_f32();

        if delta >= TICK_TIME && let Some(g) = &mut self.game {
            let mut game = g.lock().unwrap();
            while delta >= TICK_TIME {
                game.process(TICK_TIME);
                delta -= TICK_TIME;
            }

            // Si il reste un demi tick, on le rajoute pour le prochaine appel
            self.last = Instant::now() - Duration::from_secs_f32(delta);
        }
    }

    /// Dessine une image avec le moteur de rendu.
    pub fn render(&mut self) {
        self.renderer.render((&mut self.rhandle, &self.rthread));
    }
}
