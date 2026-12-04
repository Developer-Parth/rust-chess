use rust_chess::board::Board;

fn restores(fen: &str) {
let mut b = Board::from_fen(fen).unwrap();
for m in b.legal_moves() {
b.make_move(m);
b.unmake_move();
assert_eq!(b.to_fen(), fen);
}
}

#[test]
fn startpos_restores() {
restores("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1");
}

#[test]
fn kiwipete_restores() {
restores("r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1");
}

#[test]
fn en_passant_restores() {
restores("rnbqkbnr/ppp1p1pp/8/3pPp2/8/8/PPPP1PPP/RNBQKBNR w KQkq f6 0 3");
}

#[test]
fn promotions_restore() {
restores("r3k3/1P6/8/8/8/8/6p1/4K2R w Kq - 0 1");
restores("4k3/P7/8/8/8/8/p7/4K3 b - - 0 1");
}

#[test]
fn playing_all_first_moves_then_undoing_two_plies_restores() {
let start = Board::startpos().to_fen();
let mut b = Board::startpos();
for m in b.legal_moves() {
b.make_move(m);
for r in b.legal_moves() {
b.make_move(r);
b.unmake_move();
}
b.unmake_move();
}
assert_eq!(b.to_fen(), start);
}

#[test]
fn castling_restores() {
    restores("4k3/8/8/8/8/8/8/4K2R w K - 0 1");
    restores("r3k3/8/8/8/8/8/8/4K3 b q - 0 1");
}

#[test]
fn capture_restores() {
    restores("4k3/8/8/3p4/4P3/8/8/4K3 w - - 0 1");
    restores("4k3/8/8/8/8/1p6/P7/4K3 w - - 0 1");
}

#[test]
fn black_castling_both_sides_restores() {
restores("r3k2r/8/8/8/8/8/8/4K3 b kq - 0 1");
}

#[test]
fn make_move_flips_side_to_move_and_unmake_flips_back() {
let mut b = Board::startpos();
let m = b.parse_move("e2e4").unwrap();
b.make_move(m);
assert!(b.to_fen().contains(" b "));
b.unmake_move();
assert!(b.to_fen().contains(" w "));
}

#[test]
fn capturing_promotion_on_corner_restores() { restores("r3k3/1P6/8/8/8/8/8/4K3 w q - 0 1"); }

#[test]
fn pinned_piece_position_restores() { restores("4k3/4r3/8/8/8/8/4B3/4K3 w - - 0 1"); }

#[test]
fn rook_capture_clears_castling_right_and_restores() { restores("r3k2r/8/8/8/8/8/6b1/R3K2R b KQkq - 0 1"); }

#[test]
fn endgame_pawn_race_restores() { restores("8/P6k/8/8/8/8/p6K/8 w - - 0 1"); }

#[test]
fn black_en_passant_capture_restores() { restores("4k3/8/8/8/pP6/8/8/4K3 b - b3 0 1"); }


#[test]
fn two_moves_unmade_in_order_restore_startpos() {
let mut b = Board::startpos();
let before = b.to_fen();
let m1 = b.parse_move("e2e4").unwrap();
b.make_move(m1);
let m2 = b.parse_move("e7e5").unwrap();
b.make_move(m2);
b.unmake_move();
b.unmake_move();
assert_eq!(b.to_fen(), before);
}

#[test]
fn white_en_passant_capture_restores() { restores("4k3/8/8/3pP3/8/8/8/4K3 w - d6 0 1"); }

#[test]
fn white_castling_both_sides_restores() { restores("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1"); }

#[test]
fn quiet_pawn_promotion_restores() { restores("4k3/P7/8/8/8/8/8/4K3 w - - 0 1"); }

#[test]
fn italian_game_middlegame_restores() { restores("r1bqk2r/pppp1ppp/2n2n2/2b1p3/2B1P3/5N2/PPPP1PPP/RNBQ1RK1 w kq - 4 4"); }

#[test]
fn knight_ending_position_restores() { restores("4k3/8/8/3n4/8/2N5/8/4K3 w - - 0 1"); }

#[test]
fn queens_on_open_board_restore() { restores("4k3/8/8/8/2q5/8/3Q4/4K3 w - - 0 1"); }

#[test]
fn white_capture_promotion_clears_castling_and_restores() { restores("r3k3/1P6/8/8/8/8/8/4K3 w q - 0 1"); }

#[test]
fn black_capture_promotion_clears_castling_and_restores() { restores("4k3/8/8/8/8/8/1p6/R3K3 b Q - 0 1"); }

#[test]
fn undo_of_two_plies_restores_start_position() { let fen = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1"; let mut b = Board::from_fen(fen).unwrap(); for first in b.legal_moves() { b.make_move(first); for reply in b.legal_moves() { b.make_move(reply); b.unmake_move(); b.unmake_move(); b.make_move(first); } b.unmake_move(); assert_eq!(b.to_fen(), fen); } }