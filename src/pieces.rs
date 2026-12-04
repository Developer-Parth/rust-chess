use macroquad::prelude::*;
use std::cell::RefCell;
use std::collections::HashMap;

thread_local! {
    static CACHE: RefCell<HashMap<String, Texture2D>> = RefCell::new(HashMap::new());
}

fn bytes(key: &str) -> &'static [u8] {
    match key {
        "wp" => &include_bytes!("../assets/export/wp.png")[..],
        "wr" => &include_bytes!("../assets/export/wr.png")[..],
        "wn" => &include_bytes!("../assets/export/wn.png")[..],
        "wb" => &include_bytes!("../assets/export/wb.png")[..],
        "wq" => &include_bytes!("../assets/export/wq.png")[..],
        "wk" => &include_bytes!("../assets/export/wk.png")[..],
        "bp" => &include_bytes!("../assets/export/bp.png")[..],
        "br" => &include_bytes!("../assets/export/br.png")[..],
        "bn" => &include_bytes!("../assets/export/bn.png")[..],
        "bb" => &include_bytes!("../assets/export/bb.png")[..],
        "bq" => &include_bytes!("../assets/export/bq.png")[..],
        _ => &include_bytes!("../assets/export/bk.png")[..],
    }
}
pub fn backdrop_radius(size: f32) -> f32 { size * 0.42 }
pub fn backdrop_tint() -> Color { Color::new(0.92, 0.90, 0.86, 0.35) }
pub fn outline_tint() -> Color { Color::new(0.13, 0.12, 0.1, 0.9) }
pub fn outline_offsets(size: f32) -> [(f32, f32); 4] { let o = (size * 0.03).max(1.0); [(-o, 0.0), (o, 0.0), (0.0, -o), (0.0, o)] }

pub fn draw_piece(white: bool, kind: char, x: f32, y: f32, size: f32) {
    let side = if white { 'w' } else { 'b' };
    let key = format!("{}{}", side, kind.to_ascii_lowercase());
    CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        let tex = cache.entry(key.clone()).or_insert_with(|| {
            let t = Texture2D::from_file_with_format(bytes(&key), Some(ImageFormat::Png));
            t.set_filter(FilterMode::Linear);
            t
        });
        let params = DrawTextureParams {
            dest_size: Some(vec2(size, size)),
            ..Default::default()
        };
if white {
for (dx, dy) in outline_offsets(size) {
draw_texture_ex(tex, x + dx, y + dy, outline_tint(), params.clone());
}
}
        draw_texture_ex(tex, x, y, WHITE, params);
    });
}
