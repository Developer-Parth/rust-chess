use macroquad::prelude::*;

pub fn draw_status(human_turn: bool, over: bool, in_check: bool) {
    if over {
        return;
    }let text = status_text(human_turn, in_check);
    draw_text(text, 100.0, 636.0, 28.0, Color::from_rgba(186, 186, 186, 255));
}

pub fn status_text(human_turn: bool, in_check: bool) -> &'static str { match (human_turn, in_check) { (true, true) => "Check! Your move", (true, false) => "Your move", (false, true) => "Check! Engine thinking", (false, false) => "Engine thinking" } }
pub fn end_text(in_check: bool) -> &'static str { if in_check { "Checkmate" } else { "Stalemate" } }
pub fn is_last_move_square(last: Option<(u8, u8)>, sq: u8) -> bool { matches!(last, Some((a, b)) if a == sq || b == sq) }
pub fn rank_label(sq: u8, white_bottom: bool) -> Option<char> { let edge = if white_bottom { 0 } else { 7 }; if sq % 8 == edge { Some((b'1' + sq / 8) as char) } else { None } }
pub fn file_label(sq: u8, white_bottom: bool) -> Option<char> { let edge = if white_bottom { 0 } else { 7 }; if sq / 8 == edge { Some((b'a' + sq % 8) as char) } else { None } }
pub fn captured_summary(kinds: &[char]) -> String { let mut out = String::new(); for k in [(char::from(81u8)), (char::from(82u8)), (char::from(66u8)), (char::from(78u8)), (char::from(80u8))] { for _ in kinds.iter().filter(|c| c.to_ascii_uppercase() == k) { out.push(k); } } out }
pub fn move_rows(log: &[(String, Option<char>)]) -> Vec<String> { log.chunks(2).enumerate().map(|(i, p)| { let mut s = (i + 1).to_string() + ". " + &p[0].0; if let Some(m) = p.get(1) { s.push(32u8 as char); s.push_str(&m.0); } s }).collect() }