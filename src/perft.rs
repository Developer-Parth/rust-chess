use crate::board::Board;

impl Board {
    pub fn perft(&mut self, depth: u32) -> u64 {
        if depth == 0 {
            return 1;
        }
        let moves = self.legal_moves();
        if depth == 1 {
            return moves.len() as u64;
        }
        let mut nodes = 0;
        for m in moves {
            self.make_move(m);
            nodes += self.perft(depth - 1);
            self.unmake_move();
        }
        nodes
    }

    pub fn divide(&mut self, depth: u32) -> Vec<(String, u64)> {
        let mut rows = Vec::new();
        for m in self.legal_moves() {
            self.make_move(m);
            let count = if depth <= 1 { 1 } else { self.perft(depth - 1) };
            self.unmake_move();
            rows.push((m.to_uci(), count));
        }
        rows
    }
}