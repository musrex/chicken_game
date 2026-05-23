use macroquad::prelude::*;

#[macroquad::main("Chicken-Game")]
async fn main() {
    loop {
        clear_background(RED);
        next_frame().await
    }
}
