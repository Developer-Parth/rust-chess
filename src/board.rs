use crate::types::*;

pub const START_FEN: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";

pub const CASTLE_WK: u8 = 1;
pub const CASTLE_WQ: u8 = 2;
pub const CASTLE_BK: u8 = 4;
pub const CASTLE_BQ: u8 = 8;

pub const KNIGHT_STEPS: [(i8, i8); 8] = [
    (1, 2),
    (2, 1),
    (2, -1),
    (1, -2),
    (-1, -2),
    (-2, -1),
    (-2, 1),
    (-1, 2),
];
pub const KING_STEPS: [(i8, i8); 8] = [
    (1, 0),
    (1, 1),
    (0, 1),
    (-1, 1),
    (-1, 0),
    (-1, -1),
    (0, -1),
    (1, -1),
];
pub const BISHOP_DIRS: [(i8, i8); 4] = [(1, 1), (-1, 1), (-1, -1), (1, -1)];
pub const ROOK_DIRS: [(i8, i8); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];

#[derive(Clone, Copy)]
pub struct Undo {
    pub mv: Move,
    pub captured: Option<Piece>,
    pub castling: u8,
    pub ep: Option<u8>,
    pub halfmove: u32,
}

#[derive(Clone)]
pub struct Board {
    pub squares: [Option<Piece>; 64],
    pub side: Color,
    pub castling: u8,
    pub ep: Option<u8>,
    pub halfmove: u32,
    pub fullmove: u32,
    pub history: Vec<Undo>,
}

pub fn offset(sq: u8, df: i8, dr: i8) -> Option<u8> {
    let f = (sq % 8) as i8 + df;
    let r = (sq / 8) as i8 + dr;
    if !(0..8).contains(&f) || !(0..8).contains(&r) {
        return None;
    }
    Some((r * 8 + f) as u8)
}

impl Board {
    pub fn empty() -> Board {
        Board {
            squares: [None; 64],
            side: Color::White,
            castling: 0,
            ep: None,
            halfmove: 0,
            fullmove: 1,
            history: Vec::new(),
        }
    }

    pub fn startpos() -> Board {
        Board::from_fen(START_FEN).expect("start position")
    }

    pub fn from_fen(fen: &str) -> Result<Board, String> {
        let parts: Vec<&str> = fen.split_whitespace().collect();
        if parts.len() < 4 {
            return Err("fen needs at least four fields".to_string());
        }
        let mut board = Board::empty();
        let mut rank: i8 = 7;
        let mut file: i8 = 0;
        for c in parts[0].chars() {
            if c == '/' {
                if file != 8 {
                    return Err("incomplete rank in fen".to_string());
                }   
             rank -= 1;
                file = 0;
            } else if let Some(d) = c.to_digit(10) {
                file += d as i8;
            } else {
                let piece = Piece::from_fen_char(c).ok_or_else(|| format!("bad piece {}", c))?;
                if rank < 0 || file > 7 {
                    return Err("fen board is too large".to_string());
                }
                board.squares[(rank * 8 + file) as usize] = Some(piece);
                file += 1;
            }
        }

        if rank != 0 || file != 8 {
                return Err("fen must have 8 full ranks".to_string());
        }
        board.side = match parts[1] {
            "w" => Color::White,
            "b" => Color::Black,
            _ => return Err("bad side to move".to_string()),
        };
        for c in parts[2].chars() {
            match c {
                'K' => board.castling |= CASTLE_WK,
                'Q' => board.castling |= CASTLE_WQ,
                'k' => board.castling |= CASTLE_BK,
                'q' => board.castling |= CASTLE_BQ,
                '-' => {}
                _ => return Err("bad castling rights in fen".to_string()),
            }
        }
        if parts[3] != "-" {
            let sq = parse_square(parts[3]).ok_or_else(|| "bad en passant square".to_string())?;
            board.ep = Some(sq);
        }
        board.halfmove = parts.get(4).and_then(|s| s.parse().ok()).unwrap_or(0);
        board.fullmove = parts.get(5).and_then(|s| s.parse().ok()).unwrap_or(1);
        Ok(board)
    }

    pub fn to_fen(&self) -> String {
        let mut out = String::new();
        for rank in (0..8).rev() {
            let mut gap = 0;
            for file in 0..8 {
                match self.squares[rank * 8 + file] {
                    Some(p) => {
                        if gap > 0 {
                            out.push_str(&gap.to_string());
                            gap = 0;
                        }
                        out.push(p.to_fen_char());
                    }
                    None => gap += 1,
                }
            }
            if gap > 0 {
                out.push_str(&gap.to_string());
            }
            if rank > 0 {
                out.push('/');
            }
        }
        out.push(' ');
        out.push(if self.side == Color::White { 'w' } else { 'b' });
        out.push(' ');
        if self.castling == 0 {
            out.push('-');
        } else {
            for (bit, c) in [
                (CASTLE_WK, 'K'),
                (CASTLE_WQ, 'Q'),
                (CASTLE_BK, 'k'),
                (CASTLE_BQ, 'q'),
            ] {
                if self.castling & bit != 0 {
                    out.push(c);
                }
            }
        }
        out.push(' ');
        match self.ep {
            Some(sq) => out.push_str(&square_name(sq)),
            None => out.push('-'),
        }
        out.push_str(&format!(" {} {}", self.halfmove, self.fullmove));
        out
    }

    pub fn piece_at(&self, sq: u8) -> Option<Piece> {
        self.squares[sq as usize]
    }

    pub fn king_square(&self, color: Color) -> Option<u8> {
        (0..64u8).find(|&sq| self.squares[sq as usize] == Some(Piece::new(color, PieceKind::King)))
    }

    pub fn is_attacked(&self, sq: u8, by: Color) -> bool {
        let pawn_dir = if by == Color::White { -1 } else { 1 };
        for df in [-1, 1] {
            if let Some(s) = offset(sq, df, pawn_dir) {
                if self.squares[s as usize] == Some(Piece::new(by, PieceKind::Pawn)) {
                    return true;
                }
            }
        }
        for (df, dr) in KNIGHT_STEPS {
            if let Some(s) = offset(sq, df, dr) {
                if self.squares[s as usize] == Some(Piece::new(by, PieceKind::Knight)) {
                    return true;
                }
            }
        }
        for (df, dr) in KING_STEPS {
            if let Some(s) = offset(sq, df, dr) {
                if self.squares[s as usize] == Some(Piece::new(by, PieceKind::King)) {
                    return true;
                }
            }
        }
        self.ray_hits(sq, by, &BISHOP_DIRS, PieceKind::Bishop)
            || self.ray_hits(sq, by, &ROOK_DIRS, PieceKind::Rook)
    }

    fn ray_hits(&self, sq: u8, by: Color, dirs: &[(i8, i8)], slider: PieceKind) -> bool {
        for &(df, dr) in dirs {
            let mut cur = sq;
            while let Some(next) = offset(cur, df, dr) {
                if let Some(p) = self.squares[next as usize] {
                    if p.color == by && (p.kind == slider || p.kind == PieceKind::Queen) {
                        return true;
                    }
                    break;
                }
                cur = next;
            }
        }
        false
    }

    pub fn king_attacked(&self, color: Color) -> bool {
        match self.king_square(color) {
            Some(k) => self.is_attacked(k, color.opposite()),
            None => false,
        }
    }

    pub fn in_check(&self) -> bool {
        self.king_attacked(self.side)
    }
}