use codects::bitboard::print_bitboard;
use codects::board::{Board, Color};

fn main() {
    let board = Board::start_position();

    print!("{board}");

    print_bitboard(board.occupancy(Color::White));
    print_bitboard(board.occupancy(Color::Black));
}
