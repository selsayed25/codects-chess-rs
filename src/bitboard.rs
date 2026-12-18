pub type Square = u8;

pub type Bitboard = u64;

pub fn set_bit(board: &mut Bitboard, square: Square) {
    *board |= 1u64 << square;
}

pub fn clear_bit(board: &mut Bitboard, square: Square) {
    *board &= !(1u64 << square);
}

pub fn get_bit(board: Bitboard, square: Square) -> bool {
    board & (1u64 << square) != 0
}

pub fn print_bitboard(board: Bitboard) {
    for rank in (0..8).rev() {
        for file in 0..8 {
            let square = rank * 8 + file;

            let c = if get_bit(board, square) { '1' } else { '.' };

            print!("{c}");
        }

        println!();
    }
}
