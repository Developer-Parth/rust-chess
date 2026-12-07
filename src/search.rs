pub fn start_clock() { DL.with(|d| d.set(std::time::Instant::now() + std::time::Duration::from_secs(2)));  ABORTED.with(|a| a.set(false));}
thread_local! { static DL: std::cell::Cell<std::time::Instant> = std::cell::Cell::new(std::time::Instant::now() + std::time::Duration::from_secs(3)); }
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
        -(s + b)
    });
    moves
}
fn quiesce(board: &mut Board, ply: i32, mut alpha: i32, beta: i32, nodes: &mut u64) -> i32 { *nodes += 1; let stand = board.evaluate(); if stand >= beta { return beta; } if stand > alpha { alpha = stand; } if stand + 1000 < alpha { return alpha; } let moves: Vec<Move> = ordered_moves(board).into_iter().filter(|m| m.promotion.is_some() || board.piece_at(m.to).is_some()).collect(); for m in moves { board.make_move(m); let score = -quiesce(board, ply + 1, -beta, -alpha, nodes); board.unmake_move(); if score >= beta { return beta; } if score > alpha { alpha = score; } } alpha }
fn alpha_beta(board: &mut Board, depth: u32, ply: i32, mut alpha: i32, beta: i32, nodes: &mut u64) -> i32  {
        if DL.with(|d| *nodes & 1023 == 0 && std::time::Instant::now() > d.get()) { ABORTED.with(|a| a.set(true)); return board.evaluate(); }
*nodes += 1; if *nodes > 800_000 { return board.evaluate(); }
    if depth == 0 {
        return quiesce(board, ply, alpha, beta, nodes);
    }
    let moves = ordered_moves_with_killers(board, ply);
    if moves.is_empty() {
        return if board.in_check() { -MATE + ply } else { 0 };
    }
    for m in moves {
        board.make_move(m);
        let score = -alpha_beta(board, depth - 1, ply + 1, -beta, -alpha, nodes);
        board.unmake_move();
        if score >= beta {
            if order_score(board, m) == 0 {
                KILLERS.with(|k| {
                    let mut t = k.borrow_mut();
                    let p = (ply as usize).min(127);
                    if t[p][0] != Some(m) {
                        t[p][1] = t[p][0];
                        t[p][0] = Some(m);
                    }
                });
            }
            return beta;
        }
        if score > alpha {
            alpha = score;
        }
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
            score: alpha,
            nodes,
        }
    }
}
pub fn deadline_aborted() -> bool { ABORTED.with(|a| a.get()) }
thread_local! { static ABORTED: std::cell::Cell<bool> = std::cell::Cell::new(false); }
thread_local! { static KILLERS: std::cell::RefCell<[[Option<Move>; 2]; 128]> = std::cell::RefCell::new([[None, None]; 128]); }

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
}