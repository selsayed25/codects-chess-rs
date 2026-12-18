# Codects Chess, but in Rust!

A chess engine written from scratch in Rust. It uses no external chess libraries and is not based on Stockfish.

This project is a port of the original C version of the project (which is also still being developed, just not as much), [codects-chess](https://github.com/selsayed25)

## Current Status

Work in progress. What's built (and hopefully works):

- **Bitboards**: each piece type gets its own 64-bit integer, one bit per square (a1 = 0, h8 = 63).
- **Board state**: 12 piece bitboards, side to move, castling rights and the en passant square.
- **Starting position** and a text board printer.
- **Occupancy** bitboards for each color.
- **Moves**: a `Move` type with promotion and flags (capture, double push, en passant, castling).
- **`make_move`**: handles captures, en passant, promotion, castling (including the rook) and updating castling rights.

## Building and Running

You need a Rust toolchain. Install one with [rustup](https://rustup.rs).

```sh
cargo run
cargo test
```

Example output:

```
8 r n b q k b n r
7 p p p p p p p p
6 . . . . . . . .
5 . . . . . . . .
4 . . . . . . . .
3 . . . . . . . .
2 P P P P P P P P
1 R N B Q K B N R
 
  a b c d e f g h
 
Side to move: white
Castling: KQkq
En passant: -
```
