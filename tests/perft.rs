use rust_chess::board::Board;

fn check(fen: &str, expected: &[u64]) {
    let mut board = Board::from_fen(fen).expect("valid fen");
    for (i, want) in expected.iter().enumerate() {
        let depth = (i + 1) as u32;
        assert_eq!(board.perft(depth), *want, "depth {} of {}", depth, fen);
    }
    assert_eq!(board.to_fen(), Board::from_fen(fen).unwrap().to_fen());
}

#[test]
fn start_position() {
    check(
        "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
        &[20, 400, 8902, 197281],
    );
}

#[test]
fn kiwipete() {
    check(
        "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
        &[48, 2039, 97862],
    );
}

#[test]
fn rook_endgame() {
    check("8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1", &[14, 191, 2812, 43238]);
}

#[test]
fn castling_and_promotions() {
    check(
        "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1",
        &[6, 264, 9467],
    );
}

#[test]
fn promotion_checks() {
    check(
        "rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8",
        &[44, 1486, 62379],
    );
}

#[test]
fn fen_round_trip() {
    let fen = "rnbqkbnr/pppp1ppp/8/4p3/4P3/8/PPPP1PPP/RNBQKBNR w KQkq e6 0 2";
    assert_eq!(Board::from_fen(fen).unwrap().to_fen(), fen);
}

#[test]
fn make_unmake_restores_fen() {
let mut b = Board::from_fen("r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1").unwrap();
let before = b.to_fen();
for m in b.legal_moves() {
b.make_move(m);
b.unmake_move();
assert_eq!(b.to_fen(), before);
}
}

#[test]
fn fools_mate_is_checkmate() {
let mut b = Board::from_fen("rnb1kbnr/pppp1ppp/8/4p3/6Pq/5P2/PPPPP2P/RNBQKBNR w KQkq - 1 3").unwrap();
assert!(b.in_check());
assert!(b.legal_moves().is_empty());
}

#[test]
fn corner_stalemate_has_no_moves_and_no_check() {
let mut b = Board::from_fen("7k/5Q2/6K1/8/8/8/8/8 b - - 0 1").unwrap();
assert!(!b.in_check());
assert!(b.legal_moves().is_empty());
}

fn count(fen: &str) -> usize {
Board::from_fen(fen).unwrap().legal_moves().len()
}

#[test]
fn start_position_has_twenty_moves() {
assert_eq!(count("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1"), 20);
}

#[test]
fn black_has_twenty_replies_to_e4() {
assert_eq!(count("rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1"), 20);
}

#[test]
fn kiwipete_has_forty_eight_moves() {
assert_eq!(count("r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1"), 48);
}

#[test]
fn position_six_has_forty_six_moves() {
assert_eq!(count("r4rk1/1pp1qppp/p1np1n2/2b1p1B1/2B1P1b1/P1NP1N2/1PP1QPPP/R4RK1 w - - 0 10"), 46);
}

#[test]
fn rook_check_leaves_three_replies() {
let mut b = Board::from_fen("4k3/8/8/8/8/8/4r3/4K3 w - - 0 1").unwrap();
assert!(b.in_check());
assert_eq!(b.legal_moves().len(), 3);
}

#[test]
fn lone_kings_are_not_in_check() {
let b = Board::from_fen("4k3/8/8/8/8/8/8/4K3 w - - 0 1").unwrap();
assert!(!b.in_check());
}

#[test]
fn both_sides_castle_both_ways_with_rooks_only() {
assert_eq!(count("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1"), 26);
assert_eq!(count("r3k2r/8/8/8/8/8/8/R3K2R b KQkq - 0 1"), 26);
}

#[test]
fn kingside_castle_is_generated() {
assert_eq!(count("4k3/8/8/8/8/8/8/4K2R w K - 0 1"), 15);
}

#[test]
fn promotion_race_position_has_twenty_four_moves() {
assert_eq!(count("n1n5/PPPk4/8/8/8/8/4Kppp/5N1N b - - 0 1"), 24);
}

#[test]
fn pinned_pawn_blocks_en_passant_discovery() {
assert_eq!(count("3k4/3p4/8/K1P4r/8/8/8/8 b - - 0 1"), 18);
}

#[test]
fn castling_rights_survive_make_unmake() {
let mut b = Board::from_fen("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1").unwrap();
let before = b.to_fen();
for m in b.legal_moves() {
b.make_move(m);
for r in b.legal_moves() {
b.make_move(r);
b.unmake_move();
}
b.unmake_move();
assert_eq!(b.to_fen(), before);
}
}

#[test]
fn promotions_restore_after_unmake() {
let mut b = Board::from_fen("n1n5/PPPk4/8/8/8/8/4Kppp/5N1N b - - 0 1").unwrap();
let before = b.to_fen();
for m in b.legal_moves() {
b.make_move(m);
b.unmake_move();
assert_eq!(b.to_fen(), before);
}
}


#[test]
fn startpos_perft_depth_one() {
let mut b = Board::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1").unwrap();
assert_eq!(b.perft(1), 20);
}

#[test]
fn startpos_perft_depth_two() {
let mut b = Board::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1").unwrap();
assert_eq!(b.perft(2), 400);
}

#[test]
fn startpos_perft_depth_three() {
let mut b = Board::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1").unwrap();
assert_eq!(b.perft(3), 8902);
}


#[test]
fn kiwipete_perft_depth_one() {
    let mut b = Board::from_fen("r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1").unwrap();
    assert_eq!(b.perft(1), 48);
}

#[test]
fn kiwipete_perft_depth_two() {
    let mut b = Board::from_fen("r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1").unwrap();
    assert_eq!(b.perft(2), 2039);
}

#[test]
fn endgame_perft_depth_one() {
    let mut b = Board::from_fen("8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1").unwrap();
    assert_eq!(b.perft(1), 14);
}

#[test]
fn endgame_perft_depth_two() {
    let mut b = Board::from_fen("8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1").unwrap();
    assert_eq!(b.perft(2), 191);
}

#[test]
fn position_four_perft_depth_one() {
    let mut b = Board::from_fen("r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1").unwrap();
    assert_eq!(b.perft(1), 6);
}

#[test]
fn position_four_perft_depth_two() {
    let mut b = Board::from_fen("r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1").unwrap();
    assert_eq!(b.perft(2), 264);
}

#[test]
fn position_four_perft_depth_three() {
    let mut b = Board::from_fen("r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1").unwrap();
    assert_eq!(b.perft(3), 9467);
}

#[test]
fn divide_counts_sum_to_perft() {
    let mut b = Board::from_fen("r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1").unwrap();
    let total: u64 = b.divide(2).into_iter().map(|pair| pair.1).sum();
    assert_eq!(total, 2039);
}

#[test]
fn position_five_perft_depth_one() {
let mut b = Board::from_fen("rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8").unwrap();
assert_eq!(b.perft(1), 44);
}

#[test]
fn position_five_perft_depth_two() {
let mut b = Board::from_fen("rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8").unwrap();
assert_eq!(b.perft(2), 1486);
}

#[test]
fn position_five_depth_three_total_is_62379() { let mut b = Board::from_fen("rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8").unwrap(); assert_eq!(b.perft(3), 62379); }

#[test]
fn black_to_move_startpos_perft_three_is_8902() { let mut b = Board::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR b KQkq - 0 1").unwrap(); assert_eq!(b.perft(3), 8902); }

#[test]
fn startpos_perft_depth_four_is_197281() { let mut b = Board::startpos(); assert_eq!(b.perft(4), 197281); }


#[test]
fn rook_endgame_perft_depth_one_is_14() { let mut b = Board::from_fen("8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1").unwrap(); assert_eq!(b.perft(1), 14); }

#[test]
fn rook_endgame_perft_depth_two_is_191() { let mut b = Board::from_fen("8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1").unwrap(); assert_eq!(b.perft(2), 191); }

#[test]
fn rook_endgame_perft_depth_three_is_2812() { let mut b = Board::from_fen("8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1").unwrap(); assert_eq!(b.perft(3), 2812); }

#[test]
fn startpos_perft_depth_two_is_400_again() { let mut b = Board::startpos(); assert_eq!(b.perft(2), 400); }

#[test]
fn position_four_perft_depth_one_is_six() { let mut b = Board::from_fen("r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1").unwrap(); assert_eq!(b.perft(1), 6); }


#[test]
fn rook_endgame_perft_depth_four_is_43238() { let mut b = Board::from_fen("8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1").unwrap(); assert_eq!(b.perft(4), 43238); }

#[test]
fn kiwipete_perft_depth_three_is_97862() { let mut b = Board::from_fen("r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1").unwrap(); assert_eq!(b.perft(3), 97862); }

#[test]
fn middlegame_position_six_perft() { check("r4rk1/1pp1qppp/p1np1n2/2b1p1B1/2B1P1b1/P1NP1N2/1PP1QPPP/R4RK1 w - - 0 10", &[46, 2079, 89890]); }

#[test]
fn position_five_perft_through_depth_three() { check("rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8", &[44, 1486, 62379]); }