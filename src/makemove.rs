use crate::board::*;
use crate::types::*;

fn castle_mask(sq: u8) -> u8 {
    match sq {
        0 => !CASTLE_WQ,
        4 => !(CASTLE_WK | CASTLE_WQ),
        7 => !CASTLE_WK,
        56 => !CASTLE_BQ,
        60 => !(CASTLE_BK | CASTLE_BQ),
        63 => !CASTLE_BK,
        _ => 0xFF,
    }
}

impl Board {
    pub fn make_move(&mut self, m: Move) {
        let from = m.from as usize;
        let to = m.to as usize;
        let us = self.side;
        let piece = self.squares[from].expect("a piece on the from square");
        let mut captured = self.squares[to];
        if m.kind == MoveKind::EnPassant {
            let cap_sq = if us == Color::White { to - 8 } else { to + 8 };
            captured = self.squares[cap_sq];
            self.squares[cap_sq] = None;
        }
        self.history.push(Undo {
            mv: m,
            captured,
            castling: self.castling,
            ep: self.ep,
            halfmove: self.halfmove,
        });
        let landed = match m.promotion {
            Some(kind) => Piece::new(us, kind),
            None => piece,
        };
        self.squares[to] = Some(landed);
        self.squares[from] = None;
        let base = if us == Color::White { 0 } else { 56 };
        match m.kind {
            MoveKind::CastleKing => {
                self.squares[base + 5] = self.squares[base + 7].take();
            }
            MoveKind::CastleQueen => {
                self.squares[base + 3] = self.squares[base].take();
            }
            _ => {}
        }
        self.castling &= castle_mask(m.from) & castle_mask(m.to);
        self.ep = if m.kind == MoveKind::DoublePush {
            Some(((from + to) / 2) as u8)
        } else {
            None
        };
        if piece.kind == PieceKind::Pawn || captured.is_some() {
            self.halfmove = 0;
        } else {
            self.halfmove += 1;
        }
        if us == Color::Black {
            self.fullmove += 1;
        }
        self.side = us.opposite();
    }

    pub fn unmake_move(&mut self) {
        let undo = self.history.pop().expect("a move to take back");
        let m = undo.mv;
        self.side = self.side.opposite();
        let us = self.side;
        if us == Color::Black {
            self.fullmove -= 1;
        }
        let from = m.from as usize;
        let to = m.to as usize;
        let moved = if m.promotion.is_some() {
            Piece::new(us, PieceKind::Pawn)
        } else {
            self.squares[to].expect("a piece on the to square")
        };
        self.squares[from] = Some(moved);
        self.squares[to] = None;
        let base = if us == Color::White { 0 } else { 56 };
        match m.kind {
            MoveKind::EnPassant => {
                let cap_sq = if us == Color::White { to - 8 } else { to + 8 };
                self.squares[cap_sq] = undo.captured;
            }
            MoveKind::CastleKing => {
                self.squares[base + 7] = self.squares[base + 5].take();
            }
            MoveKind::CastleQueen => {
                self.squares[base] = self.squares[base + 3].take();
            }
            _ => self.squares[to] = undo.captured,
        }
        self.castling = undo.castling;
        self.ep = undo.ep;
        self.halfmove = undo.halfmove;
    }

    pub fn legal_moves(&mut self) -> Vec<Move> {
        let mut pseudo = Vec::with_capacity(64);
        self.pseudo_moves(&mut pseudo);
        let us = self.side;
        let mut legal = Vec::with_capacity(pseudo.len());
        for m in pseudo {
            self.make_move(m);
            if !self.king_attacked(us) {
                legal.push(m);
            }
            self.unmake_move();
        }
        legal
    }

    pub fn parse_move(&mut self, text: &str) -> Option<Move> {
        self.legal_moves().into_iter().find(|m| m.to_uci() == text)
    }
}