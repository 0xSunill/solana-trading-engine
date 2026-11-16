use day14_order_book::{OrderBook, OrderRequest, Side};

fn main() {
    let mut book = OrderBook::new(1);

    for (id, price, quantity) in [
        ("maker-101", 101, 3),
        ("maker-102", 102, 4),
        ("maker-104", 104, 8),
    ] {
        book.submit(OrderRequest::limit(id, Side::Ask, price, quantity))
            .expect("maker order should be valid");
    }

    let result = book
        .submit(OrderRequest::limit("taker-1", Side::Bid, 104, 10))
        .expect("taker order should be valid");

    println!(
        "taker filled {} lots across price levels:",
        result.total_filled()
    );
    for fill in result.fills {
        println!(
            "  {} lots from {} at price {}",
            fill.quantity, fill.maker_id, fill.price
        );
    }
    println!("unfilled: {} lots", result.unfilled);
    println!("remaining book:");
    for order in book.snapshot() {
        println!(
            "  {:?} {} lots at price {} ({})",
            order.side, order.remaining, order.price, order.id
        );
    }
}
