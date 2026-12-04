use std::cell::RefCell;
use macroquad::audio::{load_sound_from_bytes, play_sound_once, Sound};
pub enum Sfx { Move, Capture, Check, Over }
std::thread_local! { static SOUNDS: RefCell<Option<(Sound, Sound, Sound, Sound)>> = RefCell::new(None); }
pub fn tone(freq: f32, ms: u32, vol: f32) -> Vec<u8> { let rate = 11025u32; let n = rate * ms / 1000; let mut data = Vec::with_capacity(44 + n as usize * 2); data.extend_from_slice(b"RIFF"); data.extend_from_slice(&(36 + n * 2).to_le_bytes()); data.extend_from_slice(b"WAVEfmt "); data.extend_from_slice(&16u32.to_le_bytes()); data.extend_from_slice(&1u16.to_le_bytes()); data.extend_from_slice(&1u16.to_le_bytes()); data.extend_from_slice(&rate.to_le_bytes()); data.extend_from_slice(&(rate * 2).to_le_bytes()); data.extend_from_slice(&2u16.to_le_bytes()); data.extend_from_slice(&16u16.to_le_bytes()); data.extend_from_slice(b"data"); data.extend_from_slice(&(n * 2).to_le_bytes()); for i in 0..n { let t = i as f32 / rate as f32; let env = (1.0 - i as f32 / n as f32).powf(2.0); data.extend_from_slice(&(((2.0 * std::f32::consts::PI * freq * t).sin() * vol * env * 32767.0).round().clamp(-32768.0, 32767.0) as i16).to_le_bytes()); } data }
pub fn move_wav() -> Vec<u8> { tone(520.0, 90, 0.6) }
pub fn capture_wav() -> Vec<u8> { tone(180.0, 160, 0.8) }
pub fn check_wav() -> Vec<u8> { tone(880.0, 140, 0.7) }
pub fn game_over_wav() -> Vec<u8> { tone(220.0, 450, 0.8) }
pub async fn load() { let m = load_sound_from_bytes(&move_wav()).await.unwrap(); let c = load_sound_from_bytes(&capture_wav()).await.unwrap(); let k = load_sound_from_bytes(&check_wav()).await.unwrap(); let o = load_sound_from_bytes(&game_over_wav()).await.unwrap(); SOUNDS.with(|s| *s.borrow_mut() = Some((m, c, k, o))); }
pub fn play(kind: Sfx) { SOUNDS.with(|s| if let Some((m, c, k, o)) = &*s.borrow() { play_sound_once(match kind { Sfx::Move => m, Sfx::Capture => c, Sfx::Check => k, Sfx::Over => o }); }); }