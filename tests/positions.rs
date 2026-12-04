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