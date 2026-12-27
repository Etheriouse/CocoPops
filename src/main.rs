mod game;
mod interface;
mod isometric;

use interface::Window;

use crate::game::Game;

fn main() {

    
    let mut window = Window::new("CocoPops", 1600, 900, true);

    window.set_fps(144);

    window.set_game(Game::create());

    loop {
        if window.should_close() {
            break;
        }

        window.event();

        window.render();
    }
}
