use rust_chess::board::Board;

fn count(fen: &str, depth: u32) -> u64 {
Board::from_fen(fen).unwrap().perft(depth)
}

const KIWIPETE: &str = "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1";
const ENDGAME: &str = "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1";
const PROMOS: &str = "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1";

#[test]
fn kiwipete_depth_one() {
assert_eq!(count(KIWIPETE, 1), 48);
}

#[test]
fn kiwipete_depth_two() {
assert_eq!(count(KIWIPETE, 2), 2039);
}

#[test]
fn kiwipete_depth_three() {
assert_eq!(count(KIWIPETE, 3), 97862);
}

#[test]
fn endgame_depths() {
assert_eq!(count(ENDGAME, 1), 14);
assert_eq!(count(ENDGAME, 2), 191);
assert_eq!(count(ENDGAME, 3), 2812);
}

#[test]
fn promotion_position_depths() {
assert_eq!(count(PROMOS, 1), 6);
assert_eq!(count(PROMOS, 2), 264);
assert_eq!(count(PROMOS, 3), 9467);
}

#[test]
fn endgame_and_promotion_depth_four() {
assert_eq!(count(ENDGAME, 4), 43238);
assert_eq!(count(PROMOS, 4), 422333);
}

#[test]
fn position_five_matches_reference_counts() { let f = "rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8"; assert_eq!(count(f, 1), 44); assert_eq!(count(f, 2), 1486); assert_eq!(count(f, 3), 62379); }

#[test]
fn position_six_matches_reference_counts() { let f = "r4rk1/1pp1qppp/p1np1n2/2b1p1B1/2B1P1b1/P1NP1N2/1PP1QPPP/R4RK1 w - - 0 10"; assert_eq!(count(f, 1), 46); assert_eq!(count(f, 2), 2079); assert_eq!(count(f, 3), 89890); }


#[test]
fn color_flipped_endgame_matches_reference_depths() {
let f = "8/4p1p1/8/1r3P1K/kp5R/3P4/2P5/8 b - - 0 1";
assert_eq!(count(f, 1), 14);
assert_eq!(count(f, 2), 191);
assert_eq!(count(f, 3), 2812);
assert_eq!(count(f, 4), 43238);
}

#[test]
fn color_flipped_kiwipete_matches_reference_depths() {
let f = "r3k2r/pppbbppp/2n2q1P/1P2p3/3pn3/BN2PNP1/P1PPQPB1/R3K2R b KQkq - 0 1";
assert_eq!(count(f, 1), 48);
assert_eq!(count(f, 2), 2039);
assert_eq!(count(f, 3), 97862);
}


#[test]
fn position_four_color_flipped_matches_reference_counts() { let f = "r2q1rk1/pP1p2pp/Q4n2/bbp1p3/Np6/1B3NBn/pPPP1PPP/R3K2R b KQ - 0 1"; assert_eq!(count(f, 1), 6); assert_eq!(count(f, 2), 264); assert_eq!(count(f, 3), 9467); }

#[test]
fn startpos_matches_reference_depth_four() { assert_eq!(count("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1", 4), 197281); }