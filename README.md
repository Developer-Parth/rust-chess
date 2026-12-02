# rust-chess

A desktop chess game written in Rust with macroquad.

## Play

Run `cargo run --release`, pick a level (Easy, Medium, Hard, Expert) and play White against the engine.

- Click a piece to see its legal moves.
- N starts a new game at the same level.
- Esc returns to the menu.

## Build and test

`cargo test --release` runs the perft, search and level tests.

## Engine

Legal move generation, make and unmake, alpha-beta search with move ordering and a static evaluation.