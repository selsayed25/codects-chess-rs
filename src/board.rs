use std::fmt;

use crate::bitboard::{Bitboard, Square, clear_bit, get_bit, set_bit};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Color {
    White = 0,
    Black = 1,
}

impl Color {
    pub fn opposite(self) -> Color {
        match self {
            Color::White => Color::Black,
            Color::Black => Color::White,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Piece {
    WhitePawn,
    WhiteKnight,
    WhiteBishop,
    WhiteRook,
    WhiteQueen,
    WhiteKing,
    BlackPawn,
    BlackKnight,
    BlackBishop,
    BlackRook,
    BlackQueen,
    BlackKing,
}

impl Piece {
    pub const ALL: [Piece; 12] = [
        Piece::WhitePawn,
        Piece::WhiteKnight,
        Piece::WhiteBishop,
        Piece::WhiteRook,
        Piece::WhiteQueen,
        Piece::WhiteKing,
        Piece::BlackPawn,
        Piece::BlackKnight,
        Piece::BlackBishop,
        Piece::BlackRook,
        Piece::BlackQueen,
        Piece::BlackKing,
    ];

    pub fn symbol(self) -> char {
        b"PNBRQKpnbrqk"[self as usize] as char
    }
}

pub const WHITE_KINGSIDE: u8 = 1;
pub const WHITE_QUEENSIDE: u8 = 2;
pub const BLACK_KINGSIDE: u8 = 4;
pub const BLACK_QUEENSIDE: u8 = 8;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Board {
    pub pieces: [Bitboard; 12],
    pub side: Color,
    pub castling: u8,
    pub en_passant: Option<Square>,
}

impl Board {
    pub fn new() -> Board {
        Board {
            pieces: [0; 12],
            side: Color::White,
            castling: 0,
            en_passant: None,
        }
    }

    pub fn start_position() -> Board {
        use Piece::*;

        let mut board = Board::new();

        for file in 0..8 {
            board.put(WhitePawn, 8 + file);
            board.put(BlackPawn, 48 + file);
        }

        let back_rank = [
            WhiteRook,
            WhiteKnight,
            WhiteBishop,
            WhiteQueen,
            WhiteKing,
            WhiteBishop,
            WhiteKnight,
            WhiteRook,
        ];

        for (file, &piece) in back_rank.iter().enumerate() {
            let file = file as Square;
            board.put(piece, file);

            board.put(Piece::ALL[piece as usize + 6], 56 + file);
        }

        board.castling = WHITE_KINGSIDE | WHITE_QUEENSIDE | BLACK_KINGSIDE | BLACK_QUEENSIDE;

        board
    }

    pub fn put(&mut self, piece: Piece, square: Square) {
        set_bit(&mut self.pieces[piece as usize], square);
    }

    pub fn remove(&mut self, piece: Piece, square: Square) {
        clear_bit(&mut self.pieces[piece as usize], square);
    }

    pub fn piece_at(&self, square: Square) -> Option<Piece> {
        Piece::ALL
            .into_iter()
            .find(|&piece| get_bit(self.pieces[piece as usize], square))
    }

    pub fn occupancy(&self, color: Color) -> Bitboard {
        let start = color as usize * 6;
        self.pieces[start..start + 6]
            .iter()
            .fold(0, |acc, &bb| acc | bb)
    }

    pub fn move_piece(&mut self, from: Square, to: Square) {
        let Some(mover) = self.piece_at(from) else {
            return;
        };

        for bb in self.pieces.iter_mut() {
            clear_bit(bb, to);
        }

        self.remove(mover, from);
        self.put(mover, to);
    }
}

impl Default for Board {
    fn default() -> Self {
        Board::new()
    }
}

impl fmt::Display for Board {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for rank in (0..8).rev() {
            write!(f, "{} ", rank + 1)?;

            for file in 0..8 {
                let c = self.piece_at(rank * 8 + file).map_or('.', Piece::symbol);
                write!(f, "{c} ")?;
            }

            writeln!(f)?;
        }

        writeln!(f, "\n  a b c d e f g h\n")?;

        let size = match self.side {
            Color::White => "white",
            Color::Black => "black",
        };

        writeln!(f, "Side to move: {size}")?;

        write!(f, "Castling: ")?;

        if self.castling == 0 {
            write!(f, "-")?;
        }

        for (flag, c) in [
            (WHITE_KINGSIDE, 'K'),
            (WHITE_QUEENSIDE, 'Q'),
            (BLACK_KINGSIDE, 'k'),
            (BLACK_QUEENSIDE, 'q'),
        ] {
            if self.castling & flag != 0 {
                write!(f, "{c}")?;
            }
        }

        writeln!(f)?;

        write!(f, "En passant: ")?;

        match self.en_passant {
            None => writeln!(f, "-"),
            Some(sq) => writeln!(f, "{}{}", (b'a' + sq % 8) as char, sq / 8 + 1),
        }
    }
}
