use crate::board::Board;
use macroquad::prelude::*;

fn centre(sq: u8, ox: f32, oy: f32, cell: f32, flip: bool) -> (f32, f32) {
    let f = (sq % 8) as f32;
    let r = (sq / 8) as f32;
    if flip { (ox + (7.0 - f) * cell + cell / 2.0, oy + r * cell + cell / 2.0) } else { (ox + f * cell + cell / 2.0, oy + (7.0 - r) * cell + cell / 2.0) }
}

pub fn draw_hints(board: &mut Board, selected: Option<u8>, ox: f32, oy: f32, cell: f32, flip: bool) {
    if let Some(last) = board.history.last() {
        for sq in [last.mv.from, last.mv.to] {
            let (cx, cy) = centre(sq, ox, oy, cell, flip);
            let glow = Color::from_rgba(120, 220, 160, 90);
            draw_rectangle(cx - cell / 2.0, cy - cell / 2.0, cell, cell, glow);
        }
    }    if let Some(from) = selected {
        for m in board.legal_moves() {
            if m.from != from {
                continue;
            }
            let (cx, cy) = centre(m.to, ox, oy, cell, flip);
            let tone = Color::from_rgba(255, 210, 80, 220);
            if board.piece_at(m.to).is_some() {
                draw_circle_lines(cx, cy, cell * 0.42, 4.0, tone);
            } else {
                draw_circle(cx, cy, cell * 0.14, tone);
            }
        }
    }
}