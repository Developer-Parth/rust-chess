use rust_chess::board::Board;

fn count(fen: &str, depth: u32) -> u64 {
Board::from_fen(fen).unwrap().perft(depth)
}

#[test]
fn rook_endgame_position() {
let fen = "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1";
assert_eq!(count(fen, 1), 14);
assert_eq!(count(fen, 2), 191);
assert_eq!(count(fen, 3), 2812);
}

#[test]
fn promotion_heavy_position() {
let fen = "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1";
assert_eq!(count(fen, 1), 6);
assert_eq!(count(fen, 2), 264);
assert_eq!(count(fen, 3), 9467);
}

#[test]
fn tricky_middlegame_position() {
let fen = "rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8";
assert_eq!(count(fen, 1), 44);
assert_eq!(count(fen, 2), 1486);
assert_eq!(count(fen, 3), 62379);
}

#[test]
fn promotion_race_position() {
let fen = "n1n5/PPPk4/8/8/8/8/4Kppp/5N1N b - - 0 1";
assert_eq!(count(fen, 1), 24);
assert_eq!(count(fen, 2), 496);
assert_eq!(count(fen, 3), 9483);
}

#[test]
fn en_passant_gives_check_position() {
let fen = "8/8/1k6/2b5/2pP4/8/5K2/8 b - d3 0 1";
assert_eq!(count(fen, 1), 15);
assert_eq!(count(fen, 2), 126);
assert_eq!(count(fen, 3), 1928);
}

#[test]
fn en_passant_pin_position() {
let fen = "3k4/3p4/8/K1P4r/8/8/8/8 b - - 0 1";
assert_eq!(count(fen, 1), 18);
assert_eq!(count(fen, 2), 92);
assert_eq!(count(fen, 3), 1670);
}

#[test]
fn rook_endgame_pins_position() {
let fen = "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1";
assert_eq!(count(fen, 1), 14);
assert_eq!(count(fen, 2), 191);
assert_eq!(count(fen, 3), 2812);
}

#[test]
fn mirrored_development_position() {
let fen = "r4rk1/1pp1qppp/p1np1n2/2b1p1B1/2B1P1b1/P1NP1N2/1PP1QPPP/R4RK1 w - - 0 10";
assert_eq!(count(fen, 1), 46);
assert_eq!(count(fen, 2), 2079);
}

#[test]
fn promotion_heavy_white_position_counts_to_depth_three() { let fen = "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1"; assert_eq!(count(fen, 1), 6); assert_eq!(count(fen, 2), 264); assert_eq!(count(fen, 3), 9467); }

#[test]
fn promotion_heavy_black_mirror_matches_white_counts() { let fen = "r2q1rk1/pP1p2pp/Q4n2/bbp1p3/Np6/1B3NBn/pPPP1PPP/R3K2R b KQ - 0 1"; assert_eq!(count(fen, 1), 6); assert_eq!(count(fen, 2), 264); assert_eq!(count(fen, 3), 9467); }


#[test]
fn kiwipete_counts_through_depth_two_in_positions() { let fen = "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1"; assert_eq!(count(fen, 1), 48); assert_eq!(count(fen, 2), 2039); }

#[test]
fn rook_endgame_counts_through_depth_three_in_positions() { let fen = "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1"; assert_eq!(count(fen, 1), 14); assert_eq!(count(fen, 2), 191); assert_eq!(count(fen, 3), 2812); }

#[test]
fn position_five_counts_through_depth_two_in_positions() { let fen = "rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8"; assert_eq!(count(fen, 1), 44); assert_eq!(count(fen, 2), 1486); }

#[test]
fn startpos_counts_through_depth_three_in_positions() { let fen = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1"; assert_eq!(count(fen, 1), 20); assert_eq!(count(fen, 2), 400); assert_eq!(count(fen, 3), 8902); }
#[test]
fn position_four_counts_through_depth_three_in_positions() { let fen = "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1"; assert_eq!(count(fen, 1), 6); assert_eq!(count(fen, 2), 264); assert_eq!(count(fen, 3), 9467); }

#[test]
fn kiwipete_counts_to_depth_three_in_positions() { let fen = "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1"; assert_eq!(count(fen, 3), 97862); }

#[test]
fn both_sides_castling_counts_through_depth_three_in_positions() { let fen = "r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1"; assert_eq!(count(fen, 1), 26); assert_eq!(count(fen, 2), 568); assert_eq!(count(fen, 3), 13744); }

#[test]
fn underpromotion_race_counts_through_depth_three_in_positions() { let fen = "n1n5/PPPk4/8/8/8/8/4Kppp/5N1N b - - 0 1"; assert_eq!(count(fen, 1), 24); assert_eq!(count(fen, 2), 496); assert_eq!(count(fen, 3), 9483); }