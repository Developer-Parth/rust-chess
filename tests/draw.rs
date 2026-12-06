use rust_chess::board::Board;
use rust_chess::draw::{
    is_fifty_move, is_insufficient_material, is_threefold, position_key, repetition_count,
};
fn play(b: &mut Board, keys: &mut Vec<String>, from: u8, to: u8) {
    let m = *b
        .legal_moves()
        .iter()
        .find(|m| m.from == from && m.to == to)
        .unwrap();
    b.make_move(m);
    keys.push(position_key(b));
}
fn shuffle(b: &mut Board, keys: &mut Vec<String>) {
    play(b, keys, 6, 21);
    play(b, keys, 57, 42);
    play(b, keys, 21, 6);
    play(b, keys, 42, 57);
}
#[test]
fn threefold_after_two_full_shuffles() {
    let mut b = Board::startpos();
    let mut keys = vec![position_key(&b)];
    shuffle(&mut b, &mut keys);
    assert_eq!(repetition_count(&keys), 2);
    assert!(!is_threefold(&keys));
    shuffle(&mut b, &mut keys);
    assert!(is_threefold(&keys));
}
#[test]
fn different_side_to_move_is_a_different_position() {
    let mut b = Board::startpos();
    let mut keys = vec![position_key(&b)];
    play(&mut b, &mut keys, 6, 21);
    assert_ne!(keys[0], keys[1]);
    assert_eq!(repetition_count(&keys), 1);
}
#[test]
fn fifty_move_rule_triggers_at_one_hundred_plies() {
    let mut b = Board::startpos();
    let mut keys = vec![position_key(&b)];
    for _ in 0..24 {
        shuffle(&mut b, &mut keys);
    }
    assert!(!is_fifty_move(&b));
    shuffle(&mut b, &mut keys);
    assert!(is_fifty_move(&b));
}
#[test]
fn unmaking_plies_restores_earlier_position_keys() {
    let mut b = Board::startpos();
    let mut keys = vec![position_key(&b)];
    shuffle(&mut b, &mut keys);
    for _ in 0..2 {
        b.unmake_move();
        keys.pop();
    }
    assert_eq!(keys.len(), 3);
    assert_eq!(keys.last().unwrap(), &position_key(&b));
    assert_eq!(keys[2], position_key(&b));
    assert!(!is_threefold(&keys));
}
#[test]
fn insufficient_material_kings_only() {
    let b = Board::from_fen("8/8/8/8/8/8/8/K6k w - - 0 1").unwrap();
    assert!(is_insufficient_material(&b));
}
#[test]
fn insufficient_material_bishop_or_knight() {
    let b = Board::from_fen("8/8/8/8/8/8/8/KB5k w - - 0 1").unwrap();
    assert!(is_insufficient_material(&b));
    let b = Board::from_fen("8/8/8/8/8/8/8/KN5k w - - 0 1").unwrap();
    assert!(is_insufficient_material(&b));
}
#[test]
fn insufficient_material_same_color_bishops() {
    let b = Board::from_fen("5B1k/8/8/8/8/8/8/K1B5 w - - 0 1").unwrap();
    assert!(is_insufficient_material(&b));
}
#[test]
fn sufficient_material_major_pieces() {
    let b = Board::from_fen("8/8/8/8/8/8/8/KQ5k w - - 0 1").unwrap();
    assert!(!is_insufficient_material(&b));
    let b = Board::from_fen("8/8/8/8/8/8/8/KR5k w - - 0 1").unwrap();
    assert!(!is_insufficient_material(&b));
    let b = Board::from_fen("8/8/8/8/8/8/8/KP5k w - - 0 1").unwrap();
    assert!(!is_insufficient_material(&b));
    assert!(!is_insufficient_material(&Board::startpos()));
}
#[test]
fn sufficient_material_opposite_bishops() {
    let b = Board::from_fen("6Bk/8/8/8/8/8/8/K1B5 w - - 0 1").unwrap();
    assert!(!is_insufficient_material(&b));
}
