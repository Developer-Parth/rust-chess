# rust-chess

![rust-chess mid-game](screenshots/gameplay.jpg)

A LITERAL CHESS GAME. In Rust. Not "chess inside a game engine" — chess from an empty `src/` folder: every legal move, every check, every stalemate and every bad pawn structure is my own code.

No chess crate. No stock opening book — the eight opening lines in `src/book.rs` are written out by hand. No audio files: the beeps are sine tones the game generates when it loads.

## Play it

In the browser, on itch.io: https://developer-parth.itch.io/chess-in-rust

Or build it yourself — steps at the end of this README.

## Features

- **Four levels of bot (Easy, Medium, Hard, Expert)** — Easy looks one move ahead and picks from its top four, so it does not play the same game twice. Expert searches five moves deep with a two-second budget per move, so it only thinks longer when the position deserves it.
- **Two players, one keyboard** — `T` on the menu switches from the bot to two-player mode, and the board turns itself around after every move so the player to move is always at the bottom.
- **The whole rulebook** — castling both ways, en passant, promotion with a piece picker, and games that actually end: checkmate, stalemate, threefold repetition, the fifty-move rule and insufficient material all finish the game.
- **Hand-drawn pieces** — 12 pieces drawn on the Inkscape canvas, sources in `assets/src`, PNG exports in `assets/export`. No piece pack, no traced stock art.
- **Sound you can read** — the move, capture, check and game-over sounds are sine tones generated in `src/sound.rs` when the game loads. There is not one `.wav` or `.mp3` in the repo.
- **A board that tells you things** — legal-move dots for the piece you picked, last-move highlight, coordinates, captured pieces, the move list, and a 5:00 clock per side.

## Stats for nerds

A chess engine is a search problem wearing a board. For every legal move: make it, let the opponent answer, score the position, and repeat a few million times. Alpha-beta pruning throws away branches that cannot beat the best move already found, which is how a five-ply search finishes before your tea goes cold.

The bit that makes it look like it is thinking is quiescence search. A plain fixed-depth search will happily stop in the middle of a trade and decide it is winning a queen, so at the leaves the search keeps capturing until the position goes quiet.

## How it came to be

I wanted a chess game I could actually sit down and play — a friend on the same laptop, or the bot — with its own menu and its own art, and not somebody else's sloppy UI glued on top.


## AI usage

AI was used for ideation and bug fixes.
## Challenges I faced

The first Expert bot lost to me, and I do not even have a 500 rating. That was the honest moment: a fixed-depth search that stops in the middle of a trade is not strong, it is just slow. So Expert got a real search — move ordering, killer moves, a history heuristic, a transposition table, a quiescence pass and a time budget — and then a self-play check, which showed Hard and Expert playing about the same. Fixed, and fixed again.

## Running it locally

1. Clone the repo and open the folder in a terminal.
2. Run:

```
cargo run --release
```

3. Pick a level and play White against the engine.

It is a desktop game written in Rust with macroquad; the version on itch.io is the same code compiled to WebAssembly.

## Keyboard shortcuts

- `T` — switch between playing the bot and two players
- `S` — switch the side you play
- `U` — undo the last move (and the bot's reply)
- `R` — resign (`R` also picks a rook while the promotion picker is open)
- `N` — new game at the same level
- `Q` / `R` / `B` / `N` — pick a piece when a pawn promotes
- `Esc` — back to the menu
- Click a piece to see its legal moves

## Build and test

`cargo test --release` runs the perft, search and level tests.

## Engine

Legal move generation, make and unmake, alpha-beta search with move ordering and a static evaluation.

## Credits

Piece art, library credits and licences: [CREDITS.md](CREDITS.md).
