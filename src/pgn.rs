use crate::board::Board;
use crate::types::*;

fn letter(kind: PieceKind) -> char {
    match kind {
        PieceKind::Knight => 'N',
        PieceKind::Bishop => 'B',
        PieceKind::Rook => 'R',
        PieceKind::Queen => 'Q',
        PieceKind::King => 'K',
        PieceKind::Pawn => 'P',
    }
}

pub fn san(board: &mut Board, m: Move) -> String {
    let piece = board.squares[m.from as usize].expect("a piece on the from square");
    let capture = board.squares[m.to as usize].is_some() || m.kind == MoveKind::EnPassant;
    let mut text = String::new();
    if m.kind == MoveKind::CastleKing {
        text.push_str("O-O");
    } else if m.kind == MoveKind::CastleQueen {
        text.push_str("O-O-O");
    } else {
        if piece.kind == PieceKind::Pawn {
            if capture {
                text.push((b'a' + m.from % 8) as char);
            }
        } else {
            text.push(letter(piece.kind));
            let rivals: Vec<Move> = board
                .legal_moves()
                .into_iter()
                .filter(|r| {
                    r.to == m.to
                        && r.from != m.from
                        && board.squares[r.from as usize].map(|p| p.kind) == Some(piece.kind)
                })
                .collect();
            if !rivals.is_empty() {
                let same_file = rivals.iter().any(|r| r.from % 8 == m.from % 8);
                let same_rank = rivals.iter().any(|r| r.from / 8 == m.from / 8);
                if !same_file {
                    text.push((b'a' + m.from % 8) as char);
                } else if !same_rank {
                    text.push((b'1' + m.from / 8) as char);
                } else {
                    text.push((b'a' + m.from % 8) as char);
                    text.push((b'1' + m.from / 8) as char);
                }
            }
        }
        if capture {
            text.push('x');
        }
        text.push_str(&square_name(m.to));
        if let Some(p) = m.promotion {
            text.push('=');
            text.push(letter(p));
        }
    }
    board.make_move(m);
    if board.in_check() {
        if board.legal_moves().is_empty() {
            text.push('#');
        } else {
            text.push('+');
        }
    }
    board.unmake_move();
    text
}

pub fn moves_to_pgn(moves: &[Move], result: &str) -> String {
    let mut board = Board::startpos();
    let mut out = String::new();
    for (i, &m) in moves.iter().enumerate() {
        if i % 2 == 0 {
            if i > 0 {
                out.push(' ');
            }
            out.push_str(&(i / 2 + 1).to_string());
            out.push_str(". ");
        } else {
            out.push(' ');
        }
        let s = san(&mut board, m);
        board.make_move(m);
        out.push_str(&s);
    }
    out.push(' ');
    out.push_str(result);
    out
}

pub fn board_pgn(board: &Board, result: &str) -> String {
    let moves: Vec<Move> = board.history.iter().map(|u| u.mv).collect();
    moves_to_pgn(&moves, result)
}

pub fn pgn_to_moves(text: &str) -> Option<Vec<Move>> {
    let mut board = Board::startpos();
    let mut moves = Vec::new();
    let mut skip_tag = false;
    let mut skip_comment = false;
    for raw in text.split_whitespace() {
        if skip_tag {
            if raw.ends_with(']') {                skip_tag = false;
            }
            continue;
        }
        if skip_comment {
            if raw.ends_with('}') {
                skip_comment = false;
            }
            continue;
        }
        if raw.starts_with('[') {
            if !raw.ends_with(']') {
                skip_tag = true;
            }
            continue;
        }
        if raw.starts_with('{') {
            if !raw.ends_with('}') {
                skip_comment = true;
            }
            continue;
        }
        let token = if raw.starts_with(|c: char| c.is_ascii_digit()) {
            match raw.rfind('.') {
                Some(i) => &raw[i + 1..],
                None => raw,
            }
        } else {
            raw
        };
        if token.is_empty() || token == "*" || token == "1-0" || token == "0-1" || token == "1/2-1/2" {
            continue;
        }
        let clean = token.trim_end_matches(|c| c == '+' || c == '#' || c == '!' || c == '?');
        let mut found = None;
        for m in board.legal_moves() {
            let s = san(&mut board, m);
            if s.trim_end_matches(|c| c == '+' || c == '#') == clean {
                found = Some(m);
                break;
            }
        }
        let m = found?;
        board.make_move(m);
        moves.push(m);
    }
    Some(moves)
}