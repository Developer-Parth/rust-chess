use rust_chess::types::*;

#[test]
fn square_names_cover_corners() {
assert_eq!(square_name(0), "a1");
assert_eq!(square_name(7), "h1");
assert_eq!(square_name(56), "a8");
assert_eq!(square_name(63), "h8");
}

#[test]
fn parse_square_roundtrips_every_square() {
for sq in 0..64u8 {
assert_eq!(parse_square(&square_name(sq)), Some(sq));
}
}

#[test]
fn parse_square_rejects_bad_input() {
assert_eq!(parse_square("i1"), None);
assert_eq!(parse_square("a9"), None);
assert_eq!(parse_square(""), None);
}

#[test]
fn fen_chars_roundtrip_for_every_piece() {
for c in "PNBRQKpnbrqk".chars() {
let piece = Piece::from_fen_char(c).unwrap();
assert_eq!(piece.to_fen_char(), c);
}
}

#[test]
fn fen_char_sets_color_by_case() {
let white = Piece::from_fen_char(char::from(78)).unwrap();
let black = Piece::from_fen_char(char::from(110)).unwrap();
assert_eq!(white.color, Color::White);
assert_eq!(black.color, Color::Black);
assert_eq!(white.kind, PieceKind::Knight);
assert_eq!(black.kind, PieceKind::Knight);
}

#[test]
fn colors_are_opposites() {
assert_eq!(Color::White.opposite(), Color::Black);
assert_eq!(Color::Black.opposite(), Color::White);
}

#[test]
fn uci_strings_match_squares_and_promotion() {
let push = Move::new(12, 28, MoveKind::DoublePush);
assert_eq!(push.to_uci(), "e2e4");
let promo = Move::with_promotion(48, 56, PieceKind::Queen);
assert_eq!(promo.to_uci(), "a7a8q");
}

#[test]
fn parse_square_known_values() {
assert_eq!(parse_square("e4"), Some(28));
assert_eq!(parse_square("a1"), Some(0));
assert_eq!(parse_square("h8"), Some(63));
}

#[test]
fn square_name_matches_file_and_rank() {
for sq in 0..64u8 {
let name = square_name(sq);
let expected = format!("{}{}", (b'a' + sq % 8) as char, sq / 8 + 1);
assert_eq!(name, expected);
}
}

#[test]
fn promotion_suffix_matches_piece() {
let cases = [(PieceKind::Queen, "a7a8q"), (PieceKind::Rook, "a7a8r"), (PieceKind::Bishop, "a7a8b"), (PieceKind::Knight, "a7a8n")];
for (kind, uci) in cases {
assert_eq!(Move::with_promotion(48, 56, kind).to_uci(), uci);
}
}