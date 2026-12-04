# rust-chess

A desktop chess game written in Rust with macroquad.

## Play

Run `cargo run --release`, pick a level (Easy, Medium, Hard, Expert) and play White against the engine.
- T on the menu switches between playing the computer and two players.
- S on the menu switches the side you play.
- U undoes the last move and R resigns.
- A pawn reaching the last rank opens a picker for queen, rook, bishop or knight.
- Stalemate, repetition, fifty moves and insufficient material end the game as a draw.

- Click a piece to see its legal moves.
- N starts a new game at the same level.
- Esc returns to the menu.

## Build and test

`cargo test --release` runs the perft, search and level tests.

## Engine

Legal move generation, make and unmake, alpha-beta search with move ordering and a static evaluation.