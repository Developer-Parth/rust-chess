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

#[test]
fn fen_char_rejects_unknown_letter() { assert!(Piece::from_fen_char(char::from(120)).is_none()); assert!(Piece::from_fen_char(char::from(57)).is_none()); }

#[test]
fn fen_char_maps_every_white_letter_to_kind() { for (code, kind) in [(80u8, PieceKind::Pawn), (78u8, PieceKind::Knight), (66u8, PieceKind::Bishop), (82u8, PieceKind::Rook), (81u8, PieceKind::Queen), (75u8, PieceKind::King)] { let p = Piece::from_fen_char(char::from(code)).unwrap(); assert_eq!(p.kind, kind); assert_eq!(p.color, Color::White); } }


#[test]
fn fen_char_maps_every_black_letter_to_kind_and_color() { for (code, kind) in [(112u8, PieceKind::Pawn), (110u8, PieceKind::Knight), (98u8, PieceKind::Bishop), (114u8, PieceKind::Rook), (113u8, PieceKind::Queen), (107u8, PieceKind::King)] { let p = Piece::from_fen_char(char::from(code)).unwrap(); assert_eq!(p.kind, kind); assert_eq!(p.color, Color::Black); } }

#[test]
fn fen_char_rejects_digits_and_punctuation() { for code in [48u8, 49u8, 56u8, 47u8, 32u8, 45u8] { assert!(Piece::from_fen_char(char::from(code)).is_none()); } }

#[test]

fn parse_square_corner_squares_map_to_extremes() { assert_eq!(parse_square("a8"), Some(56)); assert_eq!(parse_square("h1"), Some(7)); assert_eq!(square_name(63), "h8"); assert_eq!(square_name(0), "a1"); }
#[test]
fn parse_square_rejects_out_of_range_files_and_ranks() { for s in ["a0", "a9", "i1", "`1", "z3"] { assert!(parse_square(s).is_none()); } }
#[test]
fn promotion_uci_uses_from_and_to_squares() { assert_eq!(Move::with_promotion(49, 57, PieceKind::Queen).to_uci(), "b7b8q"); assert_eq!(Move::with_promotion(50, 58, PieceKind::Rook).to_uci(), "c7c8r"); }

#[test]
fn color_indices_are_zero_for_white_and_one_for_black() { assert_eq!(Color::White.index(), 0); assert_eq!(Color::Black.index(), 1); }

#[test]
fn piece_kind_indices_follow_piece_order() { let kinds = [PieceKind::Pawn, PieceKind::Knight, PieceKind::Bishop, PieceKind::Rook, PieceKind::Queen, PieceKind::King]; for (i, kind) in kinds.iter().enumerate() { assert_eq!(kind.index(), i); } }