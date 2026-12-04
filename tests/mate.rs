use rust_chess::board::Board;

fn mate(fen: &str) -> bool {
let mut b = Board::from_fen(fen).unwrap();
b.in_check() && b.legal_moves().is_empty()
}

#[test]
fn fools_mate_is_checkmate() {
assert!(mate("rnb1kbnr/pppp1ppp/8/4p3/6Pq/5P2/PPPPP2P/RNBQKBNR w KQkq - 1 3"));
}

#[test]
fn scholars_mate_is_checkmate() {
assert!(mate("r1bqkb1r/pppp1Qpp/2n2n2/4p3/2B1P3/8/PPPP1PPP/RNB1K1NR b KQkq - 0 4"));
}

#[test]
fn back_rank_mate_is_checkmate() {
assert!(mate("R5k1/5ppp/8/8/8/8/8/6K1 b - - 0 1"));
}

#[test]
fn stalemate_is_not_checkmate() {
let mut b = Board::from_fen("k7/8/1Q6/8/8/8/8/K7 b - - 0 1").unwrap();
assert!(!b.in_check());
assert!(b.legal_moves().is_empty());
assert!(!mate("k7/8/1Q6/8/8/8/8/K7 b - - 0 1"));
}

#[test]
fn lone_king_check_has_escapes() {
let mut b = Board::from_fen("R5k1/8/8/8/8/8/8/6K1 b - - 0 1").unwrap();
assert!(b.in_check());
assert!(!b.legal_moves().is_empty());
}


#[test]
fn smothered_mate_is_checkmate() {
    assert!(mate("6rk/5Npp/8/8/8/8/8/K7 b - - 0 1"));
}

#[test]
fn queen_and_king_mate_is_checkmate() {
    assert!(mate("7k/6Q1/5K2/8/8/8/8/8 b - - 0 1"));
}

#[test]
fn arabian_mate_is_checkmate() {
    assert!(mate("7k/7R/5N2/8/8/8/8/K7 b - - 0 1"));
}

#[test]
fn fools_mate_position_has_no_legal_moves() {
let mut b = Board::from_fen("rnb1kbnr/pppp1ppp/8/4p3/6Pq/5P2/PPPPP2P/RNBQKBNR w KQkq - 1 3").unwrap();
assert!(b.in_check());
assert!(b.legal_moves().is_empty());
}

#[test]
fn blockable_check_is_not_checkmate() {
let mut b = Board::from_fen("4r1k1/8/8/8/8/8/3P1P2/R2QK3 w - - 0 1").unwrap();
assert!(b.in_check());
assert!(!b.legal_moves().is_empty());
assert!(!mate("4r1k1/8/8/8/8/8/3P1P2/R2QK3 w - - 0 1"));
}

#[test]
fn two_rook_ladder_is_checkmate() { assert!(mate("R5k1/1R6/8/8/8/8/8/6K1 b - - 0 1")); }

#[test]
fn white_back_rank_is_checkmate_when_pawns_block() { assert!(mate("6k1/8/8/8/8/8/5PPP/r5K1 w - - 0 1")); }

#[test]
fn undefended_checker_can_be_captured_so_no_mate() { assert!(!mate("4k3/8/8/8/8/8/4r3/4K3 w - - 0 1")); }

#[test]
fn quiet_position_is_not_mate() { assert!(!mate("4k3/8/8/8/8/8/8/4K3 w - - 0 1")); }

#[test]
fn startpos_is_not_mate() { assert!(!mate("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1")); }


#[test]
fn stalemate_position_is_not_checkmate_by_mate_helper() { assert!(!mate("7k/5Q2/6K1/8/8/8/8/8 b - - 0 1")); }

#[test]
fn smothered_knight_mate_is_checkmate() { assert!(mate("6rk/5Npp/8/8/8/8/8/K7 b - - 0 1")); }

#[test]
fn protected_queen_mate_in_corner_is_checkmate() { assert!(mate("7k/6Q1/6K1/8/8/8/8/8 b - - 0 1")); }

#[test]
fn epaulette_mate_is_checkmate() { assert!(mate("3rkr2/8/4Q3/8/8/8/8/4K3 b - - 0 1")); }

#[test]
fn rook_and_king_stalemate_is_not_mate() { assert!(!mate("k7/1R6/K7/8/8/8/8/8 b - - 0 1")); }

#[test]
fn supported_queen_mate_on_g7_is_checkmate() { assert!(mate("7k/6Q1/5K2/8/8/8/8/8 b - - 0 1")); }
#[test]
fn anastasias_mate_is_checkmate() { assert!(mate("7k/4N1p1/8/7R/8/8/8/6K1 b - - 0 1")); }
#[test]
fn capturable_pawn_check_is_not_mate() { assert!(!mate("4k3/8/8/3p4/4K3/8/8/8 w - - 0 1")); }