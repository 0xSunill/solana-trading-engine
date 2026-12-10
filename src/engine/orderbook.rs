use std::collections::{BTreeMap, VecDeque};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Buy,
    Sell,
}

#[derive(Debug)]
pub struct BookOrder {
    pub id: u64,
    pub side: Side,
    pub price: u64,
    pub quantity: u64,
}

pub struct OrderBook {
    bids: BTreeMap<u64, VecDeque<BookOrder>>,
    asks: BTreeMap<u64, VecDeque<BookOrder>>,
}

impl OrderBook {
    pub fn new() -> Self {
        // Initialize bids and asks
        Self {
            bids: BTreeMap::new(),
            asks: BTreeMap::new(),
        }
    }

    pub fn best_bid(&self) -> Option<u64> {
        // Return the highest buying price
        let best_bid = self.bids.last_key_value().map(|(price, _)| *price);
        best_bid
    }

    pub fn best_ask(&self) -> Option<u64> {
        // Return the lowest selling price
        let best_ask = self.asks.first_key_value().map(|(price, _)| *price);
        best_ask
    }

    pub fn add_order(&mut self, order: BookOrder) {
        let book = match order.side {
            Side::Buy => &mut self.bids,
            Side::Sell => &mut self.asks,
        };

        book.entry(order.price).or_default().push_back(order);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_empty_orderbook() {
        let book = OrderBook::new();

        assert_eq!(book.best_bid(), None);
        assert_eq!(book.best_ask(), None);
    }

    #[test]
    fn test_add_orders() {
        let mut book = OrderBook::new();

        book.add_order(BookOrder {
            id: 1,
            side: Side::Buy,
            price: 100,
            quantity: 10,
        });

        book.add_order(BookOrder {
            id: 2,
            side: Side::Buy,
            price: 102,
            quantity: 20,
        });

        book.add_order(BookOrder {
            id: 3,
            side: Side::Sell,
            price: 105,
            quantity: 15,
        });

        assert_eq!(book.best_bid(), Some(102));
        assert_eq!(book.best_ask(), Some(105));
    }

    #[test]
    fn test_fifo_priority() {
        let mut book = OrderBook::new();

        for id in 1..=3 {
            book.add_order(BookOrder {
                id,
                side: Side::Buy,
                price: 100,
                quantity: 10,
            });
        }

        let queue = book.bids.get(&100).unwrap();

        assert_eq!(queue.len(), 3);
        assert_eq!(queue[0].id, 1);
        assert_eq!(queue[1].id, 2);
        assert_eq!(queue[2].id, 3);
    }
}
