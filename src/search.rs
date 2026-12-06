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
fn quiesce(board: &mut Board, ply: i32, mut alpha: i32, beta: i32, nodes: &mut u64) -> i32 { *nodes += 1; let stand = board.evaluate(); if stand >= beta { return beta; } if stand > alpha { alpha = stand; } if stand + 1000 < alpha { return alpha; } let moves: Vec<Move> = ordered_moves(board).into_iter().filter(|m| m.promotion.is_some() || board.piece_at(m.to).is_some()).collect(); for m in moves { board.make_move(m); let score = -quiesce(board, ply + 1, -beta, -alpha, nodes); board.unmake_move(); if score >= beta { return beta; } if score > alpha { alpha = score; } } alpha }
fn alpha_beta(board: &mut Board, depth: u32, ply: i32, mut alpha: i32, beta: i32, nodes: &mut u64) -> i32  {
        if DL.with(|d| *nodes & 1023 == 0 && std::time::Instant::now() > d.get()) { ABORTED.with(|a| a.set(true)); return board.evaluate(); }
*nodes += 1; if *nodes > 800_000 { return board.evaluate(); }
    if depth == 0 {
        return quiesce(board, ply, alpha, beta, nodes);
    }
    let moves = ordered_moves(board);
    if moves.is_empty() {
        return if board.in_check() { -MATE + ply } else { 0 };
    }
    for m in moves {
        board.make_move(m);
        let score = -alpha_beta(board, depth - 1, ply + 1, -beta, -alpha, nodes);
        board.unmake_move();
        if score >= beta {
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