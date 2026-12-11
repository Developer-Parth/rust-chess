
use macroquad::prelude::*;

pub fn draw_status(human_turn: bool, over: bool, in_check: bool) {
    if over {
        return;
    }let text = status_text(human_turn, in_check);
    draw_text(text, 100.0, 628.0, 26.0, Color::from_rgba(186, 186, 186, 255));
if let Some(h) = resign_hint(over) { draw_text(h, 420.0, 628.0, 22.0, Color::from_rgba(186, 186, 186, 255)); }
}

pub fn status_text(human_turn: bool, in_check: bool) -> &'static str { match (human_turn, in_check) { (true, true) => "Check! Your move", (true, false) => "Your move", (false, true) => "Check! Engine thinking", (false, false) => "Engine thinking" } }
pub fn end_text(in_check: bool) -> &'static str { if in_check { "Checkmate" } else { "Stalemate" } }
pub fn is_last_move_square(last: Option<(u8, u8)>, sq: u8) -> bool { matches!(last, Some((a, b)) if a == sq || b == sq) }
pub fn rank_label(sq: u8, white_bottom: bool) -> Option<char> { let edge = if white_bottom { 0 } else { 7 }; if sq % 8 == edge { Some((b'1' + sq / 8) as char) } else { None } }
pub fn file_label(sq: u8, white_bottom: bool) -> Option<char> { let edge = if white_bottom { 0 } else { 7 }; if sq / 8 == edge { Some((b'a' + sq % 8) as char) } else { None } }
pub fn captured_summary(kinds: &[char]) -> String { let mut out = String::new(); for k in [(char::from(81u8)), (char::from(82u8)), (char::from(66u8)), (char::from(78u8)), (char::from(80u8))] { for _ in kinds.iter().filter(|c| c.to_ascii_uppercase() == k) { out.push(k); } } out }
pub fn move_rows(log: &[(String, Option<char>)]) -> Vec<String> { log.chunks(2).enumerate().map(|(i, p)| { let mut s = (i + 1).to_string() + ". " + &p[0].0; if let Some(m) = p.get(1) { s.push(32u8 as char); s.push_str(&m.0); } s }).collect() }

pub fn material_diff(log: &[(String, Option<char>)]) -> i32 {
    let mut d = 0;
    for (j, e) in log.iter().enumerate() {
        if let Some(k) = e.1 {
            let v = match k.to_ascii_uppercase() {
                'P' => 1,
                'N' | 'B' => 3,
                'R' => 5,
                'Q' => 9,
                _ => 0,
            };
            if j % 2 == 0 { d += v; } else { d -= v; }
        }
    }
    d
}

pub fn view_row(y: f32, top: f32, fit: usize, plies: usize) -> Option<usize> {
    if plies == 0 || fit == 0 {
        return None;
    }
    let rows = (plies + 1) / 2;
    let skip = rows.saturating_sub(fit);
    let i = ((y - top) / 24.0).floor() as i32;
    if i < 0 || i as usize >= rows - skip {
        return None;
    }
    Some((2 * (skip + i as usize) + 2).min(plies) - 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn view_row_maps_rows_to_plies() {
        assert_eq!(view_row(70.0, 58.0, 10, 4), Some(1));
        assert_eq!(view_row(94.0, 58.0, 10, 4), Some(3));
        assert_eq!(view_row(94.0, 58.0, 10, 3), Some(2));
        assert_eq!(view_row(10.0, 58.0, 10, 4), None);
        assert_eq!(view_row(70.0, 58.0, 10, 0), None);
    }
}
pub fn resign_hint(over: bool) -> Option<&'static str> { if over { None } else { Some("R to resign") } }
