use rust_chess::board::Board;
use rust_chess::level::Level;

#[test]
fn every_level_returns_a_legal_move() {
    for level in [Level::Easy, Level::Medium, Level::Hard, Level::Expert] {
        let mut b = Board::startpos();
        let m = b.choose_move(level).unwrap();
        assert!(b.legal_moves().contains(&m));
    }
}

#[test]
fn hard_and_expert_take_mate() {
    for level in [Level::Hard, Level::Expert] {
        let mut b = Board::from_fen("6k1/5ppp/8/8/8/8/8/R5K1 w - - 0 1").unwrap();
        assert_eq!(b.choose_move(level).unwrap().to_uci(), "a1a8");
    }
}

#[test]
fn no_move_when_mated() {
    let mut b = Board::from_fen("R5k1/5ppp/8/8/8/8/8/6K1 b - - 0 1").unwrap();
    assert!(b.choose_move(Level::Expert).is_none());
}


#[test]
fn depth_grows_with_level() {
assert_eq!(Level::Easy.depth(), 1);
assert_eq!(Level::Medium.depth(), 2);
assert_eq!(Level::Hard.depth(), 3);
assert_eq!(Level::Expert.depth(), 5);
}

#[test]
fn pool_shrinks_with_level() {
assert_eq!(Level::Easy.pool(), 4);
assert_eq!(Level::Medium.pool(), 2);
assert_eq!(Level::Hard.pool(), 1);
assert_eq!(Level::Expert.pool(), 1);
}

#[test]
fn level_names() {
assert_eq!(Level::Easy.name(), "Easy");
assert_eq!(Level::Medium.name(), "Medium");
assert_eq!(Level::Hard.name(), "Hard");
assert_eq!(Level::Expert.name(), "Expert");
}

#[test]
fn ranked_moves_cover_every_legal_move() {
let mut b = Board::startpos();
let ranked = b.ranked_moves(1);
assert_eq!(ranked.len(), b.legal_moves().len());
}

#[test]
fn every_level_moves_from_startpos() {
for level in [Level::Easy, Level::Medium, Level::Hard] {
let mut b = Board::startpos();
assert!(b.choose_move(level).is_some());
}
}

#[test]
fn no_level_moves_when_checkmated() {
for level in [Level::Easy, Level::Medium, Level::Hard] {
let mut b = Board::from_fen("R5k1/5ppp/8/8/8/8/8/6K1 b - - 0 1").unwrap();
assert!(b.choose_move(level).is_none());
}
}

#[test]
fn chosen_move_is_always_legal() {
for level in [Level::Easy, Level::Medium, Level::Hard] {
let mut b = Board::from_fen("r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1").unwrap();
let u = b.choose_move(level).unwrap().to_uci();
assert!(b.legal_moves().iter().any(|m| m.to_uci() == u));
}
}

#[test]
fn no_level_moves_when_stalemated() {
for level in [Level::Easy, Level::Medium, Level::Hard] {
let mut b = Board::from_fen("7k/5Q2/6K1/8/8/8/8/8 b - - 0 1").unwrap();
assert!(b.choose_move(level).is_none());
}
}

#[test]
fn chosen_move_is_legal_in_kiwipete() {
for level in [Level::Easy, Level::Medium, Level::Hard] {
let mut b = Board::from_fen("r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1").unwrap();
let u = b.choose_move(level).unwrap().to_uci();
assert!(b.legal_moves().iter().any(|m| m.to_uci() == u));
}
}

#[test]
fn all_four_every_level_moves_from_startpos() { for level in [Level::Easy, Level::Medium, Level::Hard, Level::Expert] { let mut b = Board::startpos(); assert!(b.choose_move(level).is_some()); } }

#[test]
fn expert_and_hard_capture_hanging_queen_via_level() { for level in [Level::Hard, Level::Expert] { let mut b = Board::from_fen("4k3/8/8/4q3/8/8/4Q3/4K3 w - - 0 1").unwrap(); assert_eq!(b.choose_move(level).unwrap().to_uci(), "e2e5"); } }


#[test]
fn hard_and_expert_play_back_rank_mate_via_level() {
for level in [Level::Hard, Level::Expert] {
let mut b = Board::from_fen("6k1/5ppp/8/8/8/8/8/R3K3 w - - 0 1").unwrap();
assert_eq!(b.choose_move(level).unwrap().to_uci(), "a1a8");
}
}

#[test]
fn no_level_moves_when_mated_in_fools_mate() {
for level in [Level::Easy, Level::Medium, Level::Hard, Level::Expert] {
let mut b = Board::from_fen("rnb1kbnr/pppp1ppp/8/4p3/6Pq/5P2/PPPPP2P/RNBQKBNR w KQkq - 1 3").unwrap();
assert!(b.choose_move(level).is_none());
}
}

#[test]
fn black_reply_is_legal_at_every_level() {
for level in [Level::Easy, Level::Medium, Level::Hard, Level::Expert] {
let mut b = Board::from_fen("rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1").unwrap();
let u = b.choose_move(level).unwrap().to_uci();
assert!(b.legal_moves().iter().any(|m| m.to_uci() == u));
}
}

#[test]
fn expert_captures_hanging_knight() { let mut b = Board::from_fen("4k3/8/8/8/8/n7/8/R3K3 w - - 0 1").unwrap(); assert_eq!(b.choose_move(Level::Expert).unwrap().to_uci(), "a1a3"); }

#[test]
fn every_level_finds_legal_move_in_pawn_endgame() { for level in [Level::Easy, Level::Medium, Level::Hard, Level::Expert] { let mut b = Board::from_fen("4k3/8/8/8/8/8/4P3/4K3 w - - 0 1").unwrap(); let u = b.choose_move(level).unwrap().to_uci(); assert!(b.legal_moves().iter().any(|m| m.to_uci() == u)); } }

#[test]
fn choose_move_does_not_change_position() { let mut b = Board::startpos(); let before = b.to_fen(); let _ = b.choose_move(Level::Expert); assert_eq!(b.to_fen(), before); }

#[test]
fn every_level_returns_legal_move_with_promotion_available() { for level in [Level::Easy, Level::Medium, Level::Hard, Level::Expert] { let mut b = Board::from_fen("4k3/P7/8/8/8/8/8/4K3 w - - 0 1").unwrap(); let m = b.choose_move(level).unwrap(); assert!(b.legal_moves().contains(&m)); } }

#[test]
fn every_level_returns_legal_move_with_black_castling_available() { for level in [Level::Easy, Level::Medium, Level::Hard, Level::Expert] { let mut b = Board::from_fen("r3k2r/8/8/8/8/8/8/4K3 b kq - 0 1").unwrap(); let m = b.choose_move(level).unwrap(); assert!(b.legal_moves().contains(&m)); } } #[test] fn expert_plays_back_rank_mate_in_one() { let mut b = Board::from_fen("6k1/5ppp/8/8/8/8/8/R3K3 w - - 0 1").unwrap(); let m = b.choose_move(Level::Expert).unwrap(); assert_eq!(m.to_uci(), "a1a8"); } #[test] fn expert_takes_an_undefended_queen() { let mut b = Board::from_fen("4k3/8/8/3q4/8/8/8/3RK3 w - - 0 1").unwrap(); let m = b.choose_move(Level::Expert).unwrap(); assert_eq!(m.to_uci(), "d1d5"); } #[test] fn expert_replies_from_the_start_position_within_five_seconds() { let mut b = Board::startpos(); let t = std::time::Instant::now(); let m = b.choose_move(Level::Expert); let e = t.elapsed(); println!("expert opening reply took {:?}", e); assert!(m.is_some()); assert!(e < std::time::Duration::from_secs(5)); }
#[test]
fn no_move_when_stalemated() { let mut b = Board::from_fen("7k/5Q2/6K1/8/8/8/8/8 b - - 0 1").unwrap(); assert!(b.choose_move(Level::Expert).is_none()); }

#[test]
fn no_move_for_any_level_when_stalemated() { for level in [Level::Easy, Level::Medium, Level::Hard, Level::Expert] { let mut b = Board::from_fen("7k/5Q2/6K1/8/8/8/8/8 b - - 0 1").unwrap(); assert!(b.choose_move(level).is_none()); } }
#[test]
fn no_move_for_any_level_when_mated() { for level in [Level::Easy, Level::Medium, Level::Hard, Level::Expert] { let mut b = Board::from_fen("R5k1/5ppp/8/8/8/8/8/6K1 b - - 0 1").unwrap(); assert!(b.choose_move(level).is_none()); } }
#[test] fn choose_move_leaves_the_board_unchanged_at_every_level() { for level in [Level::Easy, Level::Medium, Level::Hard, Level::Expert] { let mut b = Board::from_fen("r1bqkbnr/pppp1ppp/2n5/4p3/4P3/5N2/PPPP1PPP/RNBQKB1R w KQkq - 2 3").unwrap(); let before = b.legal_moves(); let _ = b.choose_move(level); assert_eq!(b.legal_moves(), before); } }
#[test] fn hard_takes_an_undefended_rook_and_expert_takes_a_queen_as_black() { let mut a = Board::from_fen("4k3/8/8/3r4/8/8/8/3RK3 w - - 0 1").unwrap(); let m = a.choose_move(Level::Hard).unwrap(); assert_eq!(m.to_uci(), "d1d5"); let mut b = Board::from_fen("3qk3/8/8/3Q4/8/8/8/4K3 b - - 0 1").unwrap(); let n = b.choose_move(Level::Expert).unwrap(); assert_eq!(n.to_uci(), "d8d5"); }
#[test]fn expert_plays_a_full_game_against_easy_within_time_limits() { let mut b = Board::startpos(); let mut worst = std::time::Duration::ZERO; let mut total = std::time::Duration::ZERO; let mut n = 0u32; for ply in 0..160 { if b.legal_moves().is_empty() { break; } let expert = ply % 2 == 0; let lvl = if expert { Level::Expert } else { Level::Easy }; let t = std::time::Instant::now(); let m = b.choose_move(lvl); let e = t.elapsed(); if expert { if e > worst { worst = e; } total += e; n += 1; } match m { Some(m) => { b.make_move(m); } None => break } } println!("expert replies {} worst {:?} average {:?}", n, worst, total / n.max(1)); assert!(n > 0); assert!(worst < std::time::Duration::from_secs(5)); }

#[test]
fn aborted_search_sets_deadline_flag_and_start_clock_resets_it() {
    let mut b = Board::from_fen("4k3/8/8/3q4/8/8/3RK3/8 w - - 0 1").unwrap();
    rust_chess::search::start_clock();
    std::thread::sleep(std::time::Duration::from_secs(3));
    let _ = b.search(1);
    assert!(rust_chess::search::deadline_aborted());
    rust_chess::search::start_clock();
    assert!(!rust_chess::search::deadline_aborted());
}

#[test]
fn expert_iterative_deepening_returns_legal_move() {
    let mut b = Board::startpos();
    let m = b.choose_move(Level::Expert).unwrap();
    assert!(b.legal_moves().iter().any(|x| x.to_uci() == m.to_uci()));
}