use crate::board::*;
use crate::types::*;

const PROMOTIONS: [PieceKind; 4] = [
    PieceKind::Queen,
    PieceKind::Rook,
    PieceKind::Bishop,
    PieceKind::Knight,
];

impl Board {
    pub fn pseudo_moves(&self, out: &mut Vec<Move>) {
        let us = self.side;
        for sq in 0..64u8 {
            let piece = match self.squares[sq as usize] {
                Some(p) if p.color == us => p,
                _ => continue,
            };
            match piece.kind {
                PieceKind::Pawn => self.gen_pawn(sq, out),
                PieceKind::Knight => self.gen_steps(sq, &KNIGHT_STEPS, out),
                PieceKind::Bishop => self.gen_slides(sq, &BISHOP_DIRS, out),
                PieceKind::Rook => self.gen_slides(sq, &ROOK_DIRS, out),
                PieceKind::Queen => {
                    self.gen_slides(sq, &BISHOP_DIRS, out);
                    self.gen_slides(sq, &ROOK_DIRS, out);
                }
                PieceKind::King => {
                    self.gen_steps(sq, &KING_STEPS, out);
                    self.gen_castles(out);
                }
            }
        }
    }

    fn gen_steps(&self, sq: u8, steps: &[(i8, i8)], out: &mut Vec<Move>) {
        for &(df, dr) in steps {
            if let Some(to) = offset(sq, df, dr) {
                match self.squares[to as usize] {
                    Some(p) if p.color == self.side => {}
                    _ => out.push(Move::new(sq, to, MoveKind::Quiet)),
                }
            }
        }
    }

    fn gen_slides(&self, sq: u8, dirs: &[(i8, i8)], out: &mut Vec<Move>) {
        for &(df, dr) in dirs {
            let mut cur = sq;
            while let Some(to) = offset(cur, df, dr) {
                match self.squares[to as usize] {
                    None => out.push(Move::new(sq, to, MoveKind::Quiet)),
                    Some(p) => {
                        if p.color != self.side {
                            out.push(Move::new(sq, to, MoveKind::Quiet));
                        }
                        break;
                    }
                }
                cur = to;
            }
        }
    }

    fn push_pawn_move(&self, from: u8, to: u8, out: &mut Vec<Move>) {
        let last_rank = if self.side == Color::White { 7 } else { 0 };
        if to / 8 == last_rank {
            for kind in PROMOTIONS {
                out.push(Move::with_promotion(from, to, kind));
            }
        } else {
            out.push(Move::new(from, to, MoveKind::Quiet));
        }
    }

    fn gen_pawn(&self, sq: u8, out: &mut Vec<Move>) {
        let dir: i8 = if self.side == Color::White { 1 } else { -1 };
        let start_rank = if self.side == Color::White { 1 } else { 6 };
        if let Some(one) = offset(sq, 0, dir) {
            if self.squares[one as usize].is_none() {
                self.push_pawn_move(sq, one, out);
                if sq / 8 == start_rank {
                    if let Some(two) = offset(sq, 0, 2 * dir) {
                        if self.squares[two as usize].is_none() {
                            out.push(Move::new(sq, two, MoveKind::DoublePush));
                        }
                    }
                }
            }
        }
        for df in [-1, 1] {
            let to = match offset(sq, df, dir) {
                Some(t) => t,
                None => continue,
            };
            match self.squares[to as usize] {
                Some(p) if p.color != self.side => self.push_pawn_move(sq, to, out),
                None if self.ep == Some(to) => {
                    out.push(Move::new(sq, to, MoveKind::EnPassant));
                }
                _ => {}
            }
        }
    }

    fn gen_castles(&self, out: &mut Vec<Move>) {
        let us = self.side;
        let them = us.opposite();
        let base: u8 = if us == Color::White { 0 } else { 56 };
        let (king_right, queen_right) = if us == Color::White {
            (CASTLE_WK, CASTLE_WQ)
        } else {
            (CASTLE_BK, CASTLE_BQ)
        };
        if self.castling & (king_right | queen_right) == 0 {
            return;
        }
        if self.squares[(base + 4) as usize] != Some(Piece::new(us, PieceKind::King)) {
            return;
        }
        if self.is_attacked(base + 4, them) {
            return;
        }
        let rook = Some(Piece::new(us, PieceKind::Rook));
        let empty = |off: u8| self.squares[(base + off) as usize].is_none();
        let safe = |off: u8| !self.is_attacked(base + off, them);
        if self.castling & king_right != 0
            && self.squares[(base + 7) as usize] == rook
            && empty(5)
            && empty(6)
            && safe(5)
            && safe(6)
        {
            out.push(Move::new(base + 4, base + 6, MoveKind::CastleKing));
        }
        if self.castling & queen_right != 0
            && self.squares[base as usize] == rook
            && empty(1)
            && empty(2)
            && empty(3)
            && safe(3)
            && safe(2)
        {
            out.push(Move::new(base + 4, base + 2, MoveKind::CastleQueen));
        }
    }
}