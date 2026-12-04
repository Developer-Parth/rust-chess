use rust_chess::board::Board;

fn eval(fen: &str) -> i32 {
Board::from_fen(fen).unwrap().evaluate()
}

#[test]
fn startpos_is_balanced() {
assert_eq!(eval("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1"), 0);
}

#[test]
fn extra_queen_is_positive_for_its_owner() {
assert!(eval("4k3/8/8/8/8/8/8/3QK3 w - - 0 1") > 500);
}

#[test]
fn mirrored_positions_score_the_same() {
let white = eval("4k3/8/8/8/8/8/8/3QK3 w - - 0 1");
let black = eval("3qk3/8/8/8/8/8/8/4K3 b - - 0 1");
assert_eq!(white, black);
}

#[test]
fn more_material_scores_higher() {
let rook = eval("4k3/8/8/8/8/8/8/R3K3 w - - 0 1");
let queen = eval("4k3/8/8/8/8/8/8/Q3K3 w - - 0 1");
let none = eval("4k3/8/8/8/8/8/8/4K3 w - - 0 1");
assert!(queen > rook && rook > none);
}

#[test]
fn bare_kings_are_equal() {
assert_eq!(eval("4k3/8/8/8/8/8/8/4K3 w - - 0 1"), 0);
}

#[test]
fn extra_pawn_is_positive_for_its_owner() {
assert!(eval("4k3/8/8/8/8/8/4P3/4K3 w - - 0 1") > 0);
}

#[test]
fn side_to_move_flips_the_sign() {
let white = eval("4k3/8/8/8/8/8/8/3QK3 w - - 0 1");
let black = eval("4k3/8/8/8/8/8/8/3QK3 b - - 0 1");
assert!(white > 0 && black < 0);
}

#[test]
fn mirrored_rook_positions_score_the_same() {
let white = eval("4k3/8/8/8/8/8/8/R3K3 w - - 0 1");
let black = eval("r3k3/8/8/8/8/8/8/4K3 b - - 0 1");
assert_eq!(white, black);
}

#[test]
fn mirrored_queen_positions_score_the_same() {
let white = eval("4k3/8/8/8/8/8/8/3QK3 w - - 0 1");
let black = eval("3qk3/8/8/8/8/8/8/4K3 b - - 0 1");
assert_eq!(white, black);
}

#[test]
fn mirrored_pawn_positions_score_the_same() {
let white = eval("4k3/8/8/8/8/8/4P3/4K3 w - - 0 1");
let black = eval("4k3/4p3/8/8/8/8/8/4K3 b - - 0 1");
assert_eq!(white, black);
}

#[test]
fn rook_is_worth_more_than_knight() {
let rook = eval("4k3/8/8/8/8/8/8/R3K3 w - - 0 1");
let knight = eval("4k3/8/8/8/8/8/8/1N2K3 w - - 0 1");
assert!(rook > knight);
}

#[test]
fn queen_outvalues_rook_in_symmetry_eval() { let queen = eval("4k3/8/8/8/8/8/8/Q3K3 w - - 0 1"); let rook = eval("4k3/8/8/8/8/8/8/R3K3 w - - 0 1"); assert!(queen > rook); }

#[test]
fn extra_pawn_beats_bare_kings_for_side_to_move() { let pawn = eval("4k3/8/8/8/8/8/4P3/4K3 w - - 0 1"); let bare = eval("4k3/8/8/8/8/8/8/4K3 w - - 0 1"); assert!(pawn > bare); }

#[test]
fn mirrored_lone_pawn_scores_equal_for_each_side() { let white = eval("4k3/8/8/8/8/8/4P3/4K3 w - - 0 1"); let black = eval("4k3/4p3/8/8/8/8/8/4K3 b - - 0 1"); assert_eq!(white, black); }


#[test]
fn mirrored_lone_knight_scores_equal_for_each_side() { let white = eval("4k3/8/8/8/8/8/4N3/4K3 w - - 0 1"); let black = eval("4k3/4n3/8/8/8/8/8/4K3 b - - 0 1"); assert_eq!(white, black); }

#[test]
fn mirrored_lone_bishop_scores_equal_for_each_side() { let white = eval("4k3/8/8/8/8/8/3B4/4K3 w - - 0 1"); let black = eval("4k3/3b4/8/8/8/8/8/4K3 b - - 0 1"); assert_eq!(white, black); }

#[test]
fn queen_outvalues_bishop_and_knight_in_symmetry_eval() { let queen = eval("4k3/8/8/8/8/8/8/Q3K3 w - - 0 1"); let bishop = eval("4k3/8/8/8/8/8/8/B3K3 w - - 0 1"); let knight = eval("4k3/8/8/8/8/8/8/N3K3 w - - 0 1"); assert!(queen > bishop); assert!(queen > knight); }

#[test]
fn two_rooks_outvalue_one_rook_in_symmetry_eval() { let two = eval("4k3/8/8/8/8/8/8/R3K2R w - - 0 1"); let one = eval("4k3/8/8/8/8/8/8/R3K3 w - - 0 1"); assert!(two > one); }

#[test]

fn knight_and_bishop_are_both_positive_in_symmetry_eval() { let bare = eval("4k3/8/8/8/8/8/8/4K3 w - - 0 1"); let knight = eval("4k3/8/8/8/8/8/8/N3K3 w - - 0 1"); let bishop = eval("4k3/8/8/8/8/8/8/B3K3 w - - 0 1"); assert!(knight > bare); assert!(bishop > bare); }
#[test]
fn mirrored_lone_rook_scores_equal_for_each_side() { let white = eval("4k3/8/8/8/8/8/1R6/4K3 w - - 0 1"); let black = eval("4k3/1r6/8/8/8/8/8/4K3 b - - 0 1"); assert_eq!(white, black); }
#[test]
fn mirrored_lone_queen_scores_equal_for_each_side() { let white = eval("4k3/8/8/8/8/8/1Q6/4K3 w - - 0 1"); let black = eval("4k3/1q6/8/8/8/8/8/4K3 b - - 0 1"); assert_eq!(white, black); }

fn bishop_and_knight_outvalue_a_pawn_in_symmetry_eval() { let pawn = eval("4k3/8/8/8/8/8/4P3/4K3 w - - 0 1"); let bishop = eval("4k3/8/8/8/8/8/8/3BK3 w - - 0 1"); let knight = eval("4k3/8/8/8/8/8/8/3NK3 w - - 0 1"); assert!(bishop > pawn); assert!(knight > pawn); }

#[test]
fn rook_outvalues_bishop_and_knight_in_symmetry_eval() { let rook = eval("4k3/8/8/8/8/8/8/3RK3 w - - 0 1"); let bishop = eval("4k3/8/8/8/8/8/8/3BK3 w - - 0 1"); let knight = eval("4k3/8/8/8/8/8/8/3NK3 w - - 0 1"); assert!(rook > bishop); assert!(rook > knight); }