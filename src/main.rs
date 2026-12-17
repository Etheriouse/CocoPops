use raylib;

mod game;
mod interface;
mod isometric;

use interface::Window;

fn main() {

    
    let mut window = Window::new("CocoPops", 1600, 900, true);

    window.set_fps(144);

    loop {
        if window.should_close() {
            break;
        }

        window.render();
    }
}
