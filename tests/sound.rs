use rust_chess::sound::*;
#[test]
fn tone_builds_valid_wav() { let w = tone(440.0, 100, 0.5); assert_eq!(&w[0..4], b"RIFF"); assert_eq!(&w[8..12], b"WAVE"); let data_len = u32::from_le_bytes([w[40], w[41], w[42], w[43]]) as usize; assert_eq!(w.len(), 44 + data_len); }
#[test]
fn tone_is_not_silent() { let w = tone(440.0, 100, 0.5); let loud = w[44..].chunks_exact(2).any(|c| i16::from_le_bytes([c[0], c[1]]).abs() > 1000); assert!(loud); }
#[test]
fn sounds_have_distinct_shapes() { assert!(move_wav().len() < capture_wav().len()); assert!(check_wav().len() < game_over_wav().len()); assert_ne!(move_wav(), check_wav()); }