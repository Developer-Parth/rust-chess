use rust_chess::status::status_text;

#[test]
fn check_is_announced_only_when_in_check() { assert_eq!(status_text(true, false), "Your move"); assert_eq!(status_text(true, true), "Check! Your move"); assert_eq!(status_text(false, false), "Engine thinking"); assert_eq!(status_text(false, true), "Check! Engine thinking"); }
#[test] fn end_text_names_checkmate_or_stalemate() { assert_eq!(rust_chess::status::end_text(true), "Checkmate"); assert_eq!(rust_chess::status::end_text(false), "Stalemate"); }
#[test] fn last_move_squares_cover_from_and_to_only() { let last = Some((12u8, 28u8)); assert!(rust_chess::status::is_last_move_square(last, 12)); assert!(rust_chess::status::is_last_move_square(last, 28)); assert!(!rust_chess::status::is_last_move_square(last, 20)); assert!(!rust_chess::status::is_last_move_square(None, 12)); }