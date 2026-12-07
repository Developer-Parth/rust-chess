use crate::board::Board;
use crate::eval::MATE;
use crate::types::*;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Level {
    Easy,
    Medium,
    Hard,
    Expert,
}

impl Level {
    pub fn depth(self) -> u32 {
        match self {
            Level::Easy => 1,
            Level::Medium => 2,
            Level::Hard => 3,
            Level::Expert => 5,
        }
    }
    pub fn pool(self) -> usize {
        match self {
            Level::Easy => 4,
            Level::Medium => 2,
            Level::Hard => 1,
            Level::Expert => 1,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Level::Easy => "Easy",
            Level::Medium => "Medium",
            Level::Hard => "Hard",
            Level::Expert => "Expert",
        }
    }
}

fn random_below(n: usize) -> usize {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.subsec_nanos() as u64)
        .unwrap_or(7);
    let mixed = nanos.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    ((mixed >> 33) as usize) % n.max(1)
}
impl Board {
    pub fn ranked_moves(&mut self, depth: u32) -> Vec<(Move, i32)> {
        crate::search::start_clock();
        self.ranked_moves_with_deadline(depth)
    }

    fn ranked_moves_with_deadline(&mut self, depth: u32) -> Vec<(Move, i32)> {
        let mut ranked = Vec::new();
        for m in self.legal_moves() {
            self.make_move(m);
            let reply = self.legal_moves();
            let score = if reply.is_empty() {
                if self.in_check() {
                    MATE
                } else {
                    0
                }
            } else if depth <= 1 {
                -self.evaluate()
            } else {
                -self.search(depth - 1).score
            };
            self.unmake_move();
            ranked.push((m, score));
        }
        ranked.sort_by_key(|(_, s)| -*s);
        ranked
    }
    pub fn choose_move(&mut self, level: Level) -> Option<Move> {
        if let Some(m) = crate::book::book_move(self) {
            return Some(m);
        }
        if matches!(level, Level::Expert) {
            return self.choose_move_iterative(level);
        }
        let ranked = self.ranked_moves(level.depth());
        if ranked.is_empty() {
            return None;
        }
        let pool = level.pool().min(ranked.len());
        Some(ranked[random_below(pool)].0)
    }
    fn choose_move_iterative(&mut self, level: Level) -> Option<Move> {
        crate::search::start_clock();
        let mut ranked = self.ranked_moves_with_deadline(1);
        for depth in 2..=level.depth() {
            let next = self.ranked_moves_with_deadline(depth);
            if crate::search::deadline_aborted() {
                break;
            }
            ranked = next;
        }
        if ranked.is_empty() {
            return None;
        }
        let pool = level.pool().min(ranked.len());
        Some(ranked[random_below(pool)].0)
    }
} #[test] fn expert_searches_deeper_than_every_other_level() { for l in [Level::Easy, Level::Medium, Level::Hard] { assert!(Level::Expert.depth() > l.depth()); } }