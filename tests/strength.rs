use rust_chess::board::Board;

fn board(fen: &str) -> Board {
    Board::from_fen(fen).unwrap()
}

#[test]
fn repeated_search_is_deterministic_with_killers() {
    let mut b = board("r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1");
    let first = b.search(4);
    let second = b.search(4);
    assert_eq!(first.score, second.score, "score changed: {} vs {}", first.score, second.score);
    assert_eq!(first.best, second.best, "best move changed: {:?} vs {:?}", first.best, second.best);
    assert_eq!(first.nodes, second.nodes, "node count changed: {} vs {}", first.nodes, second.nodes);
}