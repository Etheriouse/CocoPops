use raylib;

mod isometric;

use isometric::*;

fn main() {

    let (mut rl, thr) = raylib::init().resizable().title("CocoPops").build();

    rl.set_target_fps(144);

    loop {

        if rl.window_should_close() {
            break;
        }

        let _buffer = rl.begin_drawing(&thr);
    }
}
