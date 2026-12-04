use rust_chess::status::status_text;

#[test]
fn check_is_announced_only_when_in_check() { assert_eq!(status_text(true, false), "Your move"); assert_eq!(status_text(true, true), "Check! Your move"); assert_eq!(status_text(false, false), "Engine thinking"); assert_eq!(status_text(false, true), "Check! Engine thinking"); }