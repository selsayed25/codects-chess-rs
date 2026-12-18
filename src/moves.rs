use crate::bitboard::Square;
use crate::board::{Board, Color, Piece};

pub const FLAG_CAPTURE: u8 = 1;
pub const FLAG_DOUBLE_PUSH: u8 = 2;
pub const FLAG_EN_PASSANT: u8 = 4;
pub const FLAG_CASTLING: u8 = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Move {
    pub from: Square,
    pub to: Square,
    pub promotion: Option<Piece>,
    pub flags: u8,
}

impl Move {
    pub fn new(from: Square, to: Square) -> Move {
        Move {
            from,
            to,
            promotion: None,
            flags: 0,
        }
    }

    pub fn with_flags(from: Square, to: Square, flags: u8) -> Move {
        Move {
            flags,
            ..Move::new(from, to)
        }
    }
}

#[rustfmt::skip]
const CASTLING_MASK: [u8; 64] = [
    13, 15, 15, 15, 12, 15, 15, 14,
    15, 15, 15, 15, 15, 15, 15, 15,
    15, 15, 15, 15, 15, 15, 15, 15,
    15, 15, 15, 15, 15, 15, 15, 15,
    15, 15, 15, 15, 15, 15, 15, 15,
    15, 15, 15, 15, 15, 15, 15, 15,
    15, 15, 15, 15, 15, 15, 15, 15,
    7, 15, 15, 15, 3, 15, 15, 11,
];

impl Board {
    pub fn make_move(&mut self, mv: Move) {
        let Move {
            from,
            to,
            promotion,
            flags,
        } = mv;

        let (own_pawn, enemy_pawn) = match self.side {
            Color::White => (Piece::WhitePawn, Piece::BlackPawn),
            Color::Black => (Piece::BlackPawn, Piece::WhitePawn),
        };

        if flags & FLAG_EN_PASSANT != 0 {
            let captured_square = match self.side {
                Color::White => to - 8,
                Color::Black => to + 8,
            };
            self.remove(enemy_pawn, captured_square);
        }

        self.move_piece(from, to);

        if let Some(piece) = promotion {
            self.remove(own_pawn, to);
            self.put(piece, to);
        }

        if flags & FLAG_CASTLING != 0 {
            match to {
                6 => self.move_piece(7, 5),
                2 => self.move_piece(0, 3),
                62 => self.move_piece(63, 61),
                58 => self.move_piece(56, 59),
                _ => {}
            }
        }

        self.en_passant = if flags & FLAG_DOUBLE_PUSH != 0 {
            Some((from + to) / 2)
        } else {
            None
        };

        self.castling &= CASTLING_MASK[from as usize];
        self.castling &= CASTLING_MASK[to as usize];

        self.side = self.side.opposite();
    }
}
