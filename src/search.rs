pub fn start_clock() { DL.with(|d| d.set(now() + 2.0));  ABORTED.with(|a| a.set(false));}
thread_local! { static DL: std::cell::Cell<f64> = std::cell::Cell::new(now() + 3.0); }
#[cfg(not(target_arch = "wasm32"))]
fn now() -> f64 { thread_local! { static T: std::time::Instant = std::time::Instant::now(); } T.with(|t| t.elapsed().as_secs_f64()) }
#[cfg(target_arch = "wasm32")]
fn now() -> f64 { macroquad::time::get_time() }
use crate::board::Board;
use crate::eval::{piece_value, MATE};
use crate::types::*;

fn order_score(board: &Board, m: Move) -> i32 {
    let mut s = 0;
    if let Some(victim) = board.piece_at(m.to) {
        let attacker = board.piece_at(m.from).map(|p| piece_value(p.kind)).unwrap_or(0);
        s += 10 * piece_value(victim.kind) - attacker / 10 + 1000;
    }
    if let Some(promo) = m.promotion {
        s += piece_value(promo);
    }
    s
}

fn ordered_moves(board: &mut Board) -> Vec<Move> {
    let mut moves = board.legal_moves();
    moves.sort_by_cached_key(|m| -order_score(board, *m));
    moves
}
fn ordered_moves_with_killers(board: &mut Board, ply: i32) -> Vec<Move> {
    let mut moves = board.legal_moves();
    let p = (ply as usize).min(127);
    let (k1, k2) = KILLERS.with(|k| {
        let t = k.borrow();
        (t[p][0], t[p][1])
    });
    moves.sort_by_cached_key(|m| {
        let s = order_score(board, *m);
        let b = if Some(*m) == k1 || Some(*m) == k2 { 500 } else { 0 };
        let h = HISTORY.with(|t| t.borrow()[m.from as usize][m.to as usize]);
                -(s + b + h)
    });
    moves
}
fn quiesce(board: &mut Board, ply: i32, mut alpha: i32, beta: i32, nodes: &mut u64) -> i32 { *nodes += 1; let stand = board.evaluate(); if stand >= beta { return beta; } if stand > alpha { alpha = stand; } if stand + 1000 < alpha { return alpha; } let moves: Vec<Move> = ordered_moves(board).into_iter().filter(|m| m.promotion.is_some() || board.piece_at(m.to).is_some()).collect(); for m in moves { board.make_move(m); let score = -quiesce(board, ply + 1, -beta, -alpha, nodes); board.unmake_move(); if score >= beta { return beta; } if score > alpha { alpha = score; } } alpha }
fn alpha_beta(board: &mut Board, depth: u32, ply: i32, mut alpha: i32, beta: i32, nodes: &mut u64) -> i32  {
        if DL.with(|d| *nodes & 1023 == 0 && now() > d.get()) { ABORTED.with(|a| a.set(true)); return board.evaluate(); }
*nodes += 1; if *nodes > 800_000 { return board.evaluate(); }
    if depth == 0 {
        return quiesce(board, ply, alpha, beta, nodes);
    }
    let key = position_key(board);
    let alpha_start = alpha;
    if let Some(hit) = tt_probe(key, depth, ply, alpha, beta) {
        return hit;
    }
    let moves = ordered_moves_with_killers(board, ply);
    if moves.is_empty() {
        return if board.in_check() { -MATE + ply } else { 0 };
    }
    let in_check = board.in_check();
    for (i, m) in moves.into_iter().enumerate() {
        let quiet = order_score(board, m) == 0;
        board.make_move(m);
        let mut score = if i >= 4 && depth >= 3 && quiet && !in_check {
            -alpha_beta(board, depth - 2, ply + 1, -alpha - 1, -alpha, nodes)
        } else {
            alpha + 1
        };
                if score > alpha && i > 0 {
            score = -alpha_beta(board, depth - 1, ply + 1, -alpha - 1, -alpha, nodes);
        }
        if score > alpha && (i == 0 || score < beta) {
            score = -alpha_beta(board, depth - 1, ply + 1, -beta, -alpha, nodes);
        }
        board.unmake_move();
        if score >= beta {
            if order_score(board, m) == 0 {
HISTORY.with(|t| { let mut t = t.borrow_mut(); let e = &mut t[m.from as usize][m.to as usize]; *e = (*e + (depth * depth) as i32).min(400); });
                KILLERS.with(|k| {
                    let mut t = k.borrow_mut();
                    let p = (ply as usize).min(127);
                    if t[p][0] != Some(m) {
                        t[p][1] = t[p][0];
                        t[p][0] = Some(m);
                    }
                });
            }
            if !deadline_aborted() {
                tt_store(key, depth, ply, beta, TtFlag::Lower);
            }
            return beta;
        }
        if score > alpha {
            alpha = score;
        }
    }
    if !deadline_aborted() {
        let flag = if alpha > alpha_start { TtFlag::Exact } else { TtFlag::Upper };
        tt_store(key, depth, ply, alpha, flag);
    }
    alpha
}

pub struct SearchResult {
    pub best: Option<Move>,
    pub score: i32,
    pub nodes: u64,
}

impl Board {
    pub fn search(&mut self, depth: u32) -> SearchResult {
        let mut nodes = 0;
let mut best = None;
        let mut alpha = -MATE - 1;
        let beta = MATE + 1;
        for m in ordered_moves(self) {
            self.make_move(m);
            let score = -alpha_beta(self, depth.saturating_sub(1), 1, -beta, -alpha, &mut nodes);
            self.unmake_move();
            if best.is_none() || score > alpha {
                alpha = score;
                best = Some(m);
            }
        }
        SearchResult {
            best,
                        score: if best.is_none() { if self.in_check() { -MATE } else { 0 } } else { alpha },
            nodes,
        }
    }
}
pub fn deadline_aborted() -> bool { ABORTED.with(|a| a.get()) }
thread_local! { static ABORTED: std::cell::Cell<bool> = std::cell::Cell::new(false); }
thread_local! { static KILLERS: std::cell::RefCell<[[Option<Move>; 2]; 128]> = std::cell::RefCell::new([[None, None]; 128]); }
thread_local! { static HISTORY: std::cell::RefCell<[[i32; 64]; 64]> = std::cell::RefCell::new([[0; 64]; 64]); }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recorded_killer_leads_quiet_moves() {
        let mut b = Board::from_fen("r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1").unwrap();
        let plain = ordered_moves(&mut b);
        let quiet: Vec<Move> = plain.iter().copied().filter(|&m| order_score(&b, m) == 0).collect();
        assert!(quiet.len() >= 2, "need at least two quiet moves, got {}", quiet.len());
        let killer = quiet[quiet.len() - 1];
        KILLERS.with(|k| k.borrow_mut()[5][0] = Some(killer));
        let boosted = ordered_moves_with_killers(&mut b, 5);
        KILLERS.with(|k| k.borrow_mut()[5][0] = None);
        let first_quiet = boosted.iter().copied().find(|&m| order_score(&b, m) == 0);
        assert_eq!(first_quiet, Some(killer), "recorded killer should lead the quiet moves");
    }

    #[test]
    fn history_bonus_leads_quiet_moves() {
        let mut b = Board::from_fen("4k3/8/8/8/8/8/PPPP4/4K3 w - - 0 1").unwrap();
        let quiet: Vec<Move> = ordered_moves(&mut b).into_iter().filter(|&m| order_score(&b, m) == 0).collect();
        let pick = quiet[quiet.len() - 1];
        HISTORY.with(|h| h.borrow_mut()[pick.from as usize][pick.to as usize] = 300);
        let boosted = ordered_moves_with_killers(&mut b, 7);
        HISTORY.with(|h| h.borrow_mut()[pick.from as usize][pick.to as usize] = 0);
        let first = boosted.iter().copied().find(|&m| order_score(&b, m) == 0);
        assert_eq!(first, Some(pick));
    }

    #[test]
    fn pvs_keeps_forced_mate() {
        let mut b = Board::from_fen("6k1/5ppp/8/8/8/8/5PPP/R5K1 w - - 0 1").unwrap();
        let r = b.search(3);
        let m = r.best.unwrap();
        assert_eq!((m.from, m.to), (0, 56));
        assert!(r.score > MATE - 10);
    }
}

#[derive(Clone, Copy, PartialEq)]
enum TtFlag {
    Exact,
    Lower,
    Upper,
}

#[derive(Clone, Copy)]
struct TtEntry {
    depth: u32,
    score: i32,
    flag: TtFlag,
}

thread_local! {
    static TT: std::cell::RefCell<std::collections::HashMap<u64, TtEntry>> = std::cell::RefCell::new(std::collections::HashMap::new());
}
fn zobrist_rand(index: usize) -> u64 {
    let mut x = (index as u64).wrapping_add(0x9E3779B97F4A7C15);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D049BB133111EB);
    x ^ (x >> 31)
}

fn position_key(board: &Board) -> u64 {
    let mut key = 0u64;
    for sq in 0..64 {
        if let Some(p) = board.squares[sq] {
            let pi = p.kind.index() as usize * 2 + p.color.index() as usize;
            key ^= zobrist_rand(pi * 64 + sq);
        }
    }
    if board.side == crate::types::Color::Black {
        key ^= zobrist_rand(768);
    }
    key ^= zobrist_rand(769 + board.castling as usize);
    if let Some(ep) = board.ep {
        key ^= zobrist_rand(785 + (ep % 8) as usize);
    }
    key
}
fn tt_probe(key: u64, depth: u32, ply: i32, alpha: i32, beta: i32) -> Option<i32> {
    TT.with(|t| {
        let entry = match t.borrow().get(&key) {
            Some(e) => *e,
            None => return None,
        };
        if entry.depth < depth {
            return None;
        }
        let mut score = entry.score;
        if score > MATE - 1000 {
            score -= ply;
        } else if score < -(MATE - 1000) {
            score += ply;
        }
        match entry.flag {
            TtFlag::Exact => Some(score),
            TtFlag::Lower if score >= beta => Some(score),
            TtFlag::Upper if score <= alpha => Some(score),
            _ => None,
        }
    })
}
fn tt_store(key: u64, depth: u32, ply: i32, score: i32, flag: TtFlag) {
    let mut adjusted = score;
    if adjusted > MATE - 1000 {
        adjusted += ply;
    } else if adjusted < -(MATE - 1000) {
        adjusted -= ply;
    }
    TT.with(|t| {
        let mut table = t.borrow_mut();
        if table.len() >= 1_000_000 {
            table.clear();
        }
        table.insert(key, TtEntry { depth, score: adjusted, flag });
    })
}
