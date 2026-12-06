use rust_chess::board::Board;

#[test]
fn startpos_fen_round_trips() {
let b = Board::startpos();
let again = Board::from_fen(&b.to_fen()).unwrap();
assert_eq!(b.to_fen(), again.to_fen());
}

#[test]
fn startpos_fen_text() {
assert_eq!(Board::startpos().to_fen(), "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1");
}

#[test]
fn custom_fens_round_trip() {
let fens = ["r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1", "8/8/8/4k3/8/8/4P3/4K3 b - - 3 40", "4k3/8/8/8/8/8/8/4K2R w K - 0 1"];
for f in fens {
assert_eq!(Board::from_fen(f).unwrap().to_fen(), f);
}
}

#[test]
fn garbage_fen_is_rejected() {
assert!(Board::from_fen("not a fen").is_err());
assert!(Board::from_fen("").is_err());
}

#[test]
fn startpos_has_twenty_moves() {
let mut b = Board::startpos();
assert_eq!(b.legal_moves().len(), 20);
}

#[test]
fn startpos_is_not_check() {
assert!(!Board::startpos().in_check());
}

#[test]
fn fen_after_moves_updates_side_and_counters() {
    let mut b = Board::startpos();
    let m = b.parse_move("e2e3").unwrap();
    b.make_move(m);
    assert_eq!(b.to_fen(), "rnbqkbnr/pppppppp/8/8/8/4P3/PPPP1PPP/RNBQKBNR b KQkq - 0 1");
    let m = b.parse_move("e7e6").unwrap();
    b.make_move(m);
    assert_eq!(b.to_fen(), "rnbqkbnr/pppp1ppp/4p3/8/8/4P3/PPPP1PPP/RNBQKBNR w KQkq - 0 2");
}

#[test]
fn castling_right_subsets_round_trip() {
    let fens = ["r3k2r/8/8/8/8/8/8/R3K2R w Kq - 0 1", "r3k2r/8/8/8/8/8/8/R3K2R b Q - 0 1", "r3k2r/8/8/8/8/8/8/R3K2R w k - 0 1"];
    for f in fens {
        assert_eq!(Board::from_fen(f).unwrap().to_fen(), f);
    }
}

#[test]
fn malformed_fens_rejected() {
    assert!(Board::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR").is_err());
    assert!(Board::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR x KQkq - 0 1").is_err());
}

#[test]
fn en_passant_square_round_trips() {
    let f = "rnbqkbnr/ppp1pppp/8/8/3pP3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 3";
    assert_eq!(Board::from_fen(f).unwrap().to_fen(), f);
}

#[test]
fn halfmove_clock_resets_on_pawn_move() {
    let mut b = Board::startpos();
    for u in ["g1f3", "g8f6", "f3g1", "f6g8", "e2e4"] {
        let m = b.parse_move(u).unwrap();
        b.make_move(m);
    }
    assert!(b.to_fen().contains(" b KQkq e3 0 3"));
}

#[test]
fn startpos_fen_matches_standard_string() {
assert_eq!(Board::startpos().to_fen(), "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1");
}

#[test]
fn black_to_move_round_trips() {
let f = "r3k2r/8/8/8/8/8/8/R3K2R b KQkq - 5 20";
assert_eq!(Board::from_fen(f).unwrap().to_fen(), f);
}

#[test]
fn oversized_rank_is_rejected() {
assert!(Board::from_fen("rnbqkbnrr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1").is_err());
}

#[test]
fn fen_roundtrip_keeps_en_passant_square_field() {
let f = "rnbqkbnr/ppp1pppp/8/3pP3/8/8/PPPP1PPP/RNBQKBNR w KQkq d6 0 3";
assert_eq!(Board::from_fen(f).unwrap().to_fen(), f);
}

#[test]
fn fen_missing_fields_is_rejected_cleanly() {
assert!(Board::from_fen("8/8/8/8/8/8/8/8").is_err());
assert!(Board::from_fen("").is_err());
}


#[test]
fn partial_castling_rights_round_trip() { let f = "r3k2r/8/8/8/8/8/8/R3K2R w Kq - 0 1"; assert_eq!(Board::from_fen(f).unwrap().to_fen(), f); }

#[test]
fn no_castling_rights_round_trip_as_dash() { let f = "r3k2r/8/8/8/8/8/8/R3K2R b - - 12 40"; assert_eq!(Board::from_fen(f).unwrap().to_fen(), f); }

#[test]
fn unknown_side_to_move_is_rejected() { assert!(Board::from_fen("4k3/8/8/8/8/8/8/4K3 x - - 0 1").is_err()); }

#[test]
fn lone_kings_fen_round_trips() { let f = "4k3/8/8/8/8/8/8/4K3 w - - 0 1"; assert_eq!(Board::from_fen(f).unwrap().to_fen(), f); }

#[test]
fn unknown_castling_right_is_rejected() {
    assert!(Board::from_fen("4k3/8/8/8/8/8/8/4K3 w X - 0 1").is_err());
    assert!(Board::from_fen("4k3/8/8/8/8/8/8/4K3 w KQkq - 0 1").is_ok());
}