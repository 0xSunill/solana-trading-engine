use crate::OrderBook;
use crate::types::{Fill, OrderRequest, Side};

fn ask(id: &str, price: u64, quantity: u64) -> OrderRequest {
    OrderRequest::limit(id, Side::Ask, price, quantity)
}

#[test]
fn one_taker_trades_across_multiple_ask_price_levels() {
    let mut book = OrderBook::new(1);
    book.submit(ask("maker-101", 101, 3)).unwrap();
    book.submit(ask("maker-102", 102, 4)).unwrap();
    book.submit(ask("maker-104", 104, 8)).unwrap();

    let result = book
        .submit(OrderRequest::limit("taker", Side::Bid, 104, 10))
        .unwrap();

    assert_eq!(
        result.fills,
        vec![
            Fill {
                maker_id: "maker-101".into(),
                taker_id: "taker".into(),
                price: 101,
                quantity: 3
            },
            Fill {
                maker_id: "maker-102".into(),
                taker_id: "taker".into(),
                price: 102,
                quantity: 4
            },
            Fill {
                maker_id: "maker-104".into(),
                taker_id: "taker".into(),
                price: 104,
                quantity: 3
            },
        ]
    );
    assert_eq!(result.total_filled(), 10);
    assert_eq!(book.snapshot()[0].remaining, 5);
}

#[test]
fn limit_price_stops_before_an_ineligible_level() {
    let mut book = OrderBook::new(1);
    book.submit(ask("maker-101", 101, 2)).unwrap();
    book.submit(ask("maker-103", 103, 2)).unwrap();

    let result = book
        .submit(OrderRequest::limit("taker", Side::Bid, 102, 5))
        .unwrap();

    assert_eq!(result.total_filled(), 2);
    assert_eq!(result.unfilled, 3);
    assert_eq!(result.resting_quantity, 3);
    assert_eq!(book.best_ask(), Some(103));
}

#[test]
fn makers_at_the_same_price_keep_fifo_order() {
    let mut book = OrderBook::new(1);
    book.submit(ask("old", 100, 2)).unwrap();
    book.submit(ask("new", 100, 2)).unwrap();

    let result = book
        .submit(OrderRequest::market("taker", Side::Bid, 3))
        .unwrap();

    assert_eq!(result.fills[0].maker_id, "old");
    assert_eq!(result.fills[0].quantity, 2);
    assert_eq!(result.fills[1].maker_id, "new");
    assert_eq!(result.fills[1].quantity, 1);
}
