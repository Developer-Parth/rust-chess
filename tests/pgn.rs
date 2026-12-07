use rust_chess::board::Board;
use rust_chess::pgn::{board_pgn, moves_to_pgn, pgn_to_moves};

fn play(board: &mut Board, moves: &[&str]) -> Vec<rust_chess::types::Move> {
    let mut out = Vec::new();
    for text in moves {
        let m = board.parse_move(text).expect("legal move");
        board.make_move(m);
        out.push(m);
    }
    out
}

#[test]
fn exports_known_line() {
    let mut board = Board::startpos();
    let moves = play(&mut board, &["e2e4", "e7e5", "g1f3", "b8c6"]);
    assert_eq!(moves_to_pgn(&moves, "*"), "1. e4 e5 2. Nf3 Nc6 *");
}

#[test]
fn export_matches_board_history() {
    let mut board = Board::startpos();
    play(&mut board, &["e2e4", "e7e5", "g1f3"]);
    assert_eq!(board_pgn(&board, "*"), "1. e4 e5 2. Nf3 *");
}

#[test]
fn round_trip_through_pgn() {
    let mut board = Board::startpos();
    let moves = play(&mut board, &["e2e4", "e7e5", "f1c4", "b8c6", "d1h5", "g8f6", "h5f7"]);
    let pgn = moves_to_pgn(&moves, "1-0");
    assert_eq!(pgn, "1. e4 e5 2. Bc4 Nc6 3. Qh5 Nf6 4. Qxf7# 1-0");
    assert_eq!(pgn_to_moves(&pgn), Some(moves));
}

#[test]
fn import_ignores_headers_and_comments() {
    let text = "[Event \"Casual\"]\n\n1. e4 {best by test} e5 2. Nf3 *";
    let moves = pgn_to_moves(text).expect("parses");
    assert_eq!(moves.len(), 3);
}
