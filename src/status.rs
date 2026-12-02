use macroquad::prelude::*;

pub fn draw_status(human_turn: bool, over: bool) {
    if over {
        return;
    }
    let text = if human_turn { "Your move" } else { "Engine thinking" };
    draw_text(text, 120.0, 620.0, 30.0, WHITE);
}