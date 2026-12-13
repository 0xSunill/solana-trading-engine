use std::collections::{BTreeMap, HashMap, VecDeque};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Buy,
    Sell,
}

#[derive(Debug)]
pub struct BookOrder {
    pub id: u64,
    pub owner_id: u64,
    pub side: Side,
    pub price: u64,
    pub quantity: u64,
}

#[derive(Debug, PartialEq, Eq)]
pub enum BookError {
    DuplicateOrderId,
    InvalidPrice,
    InvalidQuantity,
    OrderNotFound,
    Unauthorized,
}

#[derive(Debug)]
pub struct OrderBookSnapshot {
    pub bids: Vec<PriceLevel>,
    pub asks: Vec<PriceLevel>,
    pub best_bid: Option<u64>,
    pub best_ask: Option<u64>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct PriceLevel {
    pub price: u64,
    pub quantity: u128,
    pub order_count: usize,
}

pub struct OrderBook {
    bids: BTreeMap<u64, VecDeque<BookOrder>>,
    asks: BTreeMap<u64, VecDeque<BookOrder>>,
    order_index: HashMap<u64, (Side, u64)>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Trade {
    pub maker_order_id: u64,
    pub taker_order_id: u64,
    pub maker_owner_id: u64,
    pub taker_owner_id: u64,
    pub taker_side: Side,
    pub price: u64,
    pub quantity: u64,
}

#[derive(Debug, PartialEq, Eq)]
pub struct ExecutionReport {
    pub order_id: u64,
    pub filled_quantity: u64,
    pub remaining_quantity: u64,
    pub cancelled_quantity: u64,
    pub status: OrderStatus,
    pub trades: Vec<Trade>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrderStatus {
    Open,
    PartiallyFilled,
    Filled,
    Cancelled,
}

impl OrderBook {
    // Initialize the order book
    pub fn new() -> Self {
        Self {
            bids: BTreeMap::new(),
            asks: BTreeMap::new(),
            order_index: HashMap::new(),
        }
    }

    // Highest buying price
    pub fn best_bid(&self) -> Option<u64> {
        self.bids.last_key_value().map(|(price, _)| *price)
    }

    // Lowest selling price
    pub fn best_ask(&self) -> Option<u64> {
        self.asks.first_key_value().map(|(price, _)| *price)
    }

    // Add a new order
    fn validate_order(&self, order: &BookOrder) -> Result<(), BookError> {
        if self.order_index.contains_key(&order.id) {
            return Err(BookError::DuplicateOrderId);
        }

        if order.price == 0 {
            return Err(BookError::InvalidPrice);
        }

        if order.quantity == 0 {
            return Err(BookError::InvalidQuantity);
        }

        Ok(())
    }

    fn insert_resting_order(&mut self, order: BookOrder) {
        self.order_index.insert(order.id, (order.side, order.price));

        let book = match order.side {
            Side::Buy => &mut self.bids,
            Side::Sell => &mut self.asks,
        };

        book.entry(order.price).or_default().push_back(order);
    }

    pub fn add_order(&mut self, order: BookOrder) -> Result<(), BookError> {
        self.validate_order(&order)?;

        self.insert_resting_order(order);

        Ok(())
    }

    // Find an order by its ID
    pub fn find_order(&self, id: u64) -> Option<&BookOrder> {
        let (side, price) = self.order_index.get(&id)?;

        let book = match side {
            Side::Buy => &self.bids,
            Side::Sell => &self.asks,
        };

        let queue = book.get(price)?;

        queue.iter().find(|order| order.id == id)
    }

    // Cancel an order after verifying ownership
    pub fn cancel_order(&mut self, id: u64, requester_id: u64) -> Result<BookOrder, BookError> {
        let (side, price) = *self.order_index.get(&id).ok_or(BookError::OrderNotFound)?;

        let book = match side {
            Side::Buy => &mut self.bids,
            Side::Sell => &mut self.asks,
        };

        let queue = book.get_mut(&price).ok_or(BookError::OrderNotFound)?;

        let position = queue
            .iter()
            .position(|order| order.id == id)
            .ok_or(BookError::OrderNotFound)?;

        // Verify that the requester owns the order
        if queue[position].owner_id != requester_id {
            return Err(BookError::Unauthorized);
        }

        // Remove the actual order
        let removed_order = queue.remove(position).ok_or(BookError::OrderNotFound)?;

        // Remove the price level if empty
        if queue.is_empty() {
            book.remove(&price);
        }

        // Remove the order from the index
        self.order_index.remove(&id);

        Ok(removed_order)
    }

    pub fn bid_depth(&self, limit: usize) -> Vec<PriceLevel> {
        self.bids
            .iter()
            .rev()
            .take(limit)
            .map(|(price, orders)| PriceLevel {
                price: *price,
                quantity: orders.iter().map(|order| u128::from(order.quantity)).sum(),
                order_count: orders.len(),
            })
            .collect()
    }

    pub fn ask_depth(&self, limit: usize) -> Vec<PriceLevel> {
        self.asks
            .iter()
            .take(limit)
            .map(|(price, orders)| PriceLevel {
                price: *price,
                quantity: orders.iter().map(|order| u128::from(order.quantity)).sum(),
                order_count: orders.len(),
            })
            .collect()
    }

    pub fn snapshot(&self, limit: usize) -> OrderBookSnapshot {
        OrderBookSnapshot {
            bids: self.bid_depth(limit),
            asks: self.ask_depth(limit),
            best_bid: self.best_bid(),
            best_ask: self.best_ask(),
        }
    }

    // matching engine fn
    pub fn submit_limit(&mut self, mut incoming: BookOrder) -> Result<ExecutionReport, BookError> {
        self.validate_order(&incoming)?;

        let order_id = incoming.id;
        let original_quantity = incoming.quantity;

        let (remaining, trades) = self.match_orders(
            incoming.id,
            incoming.owner_id,
            incoming.side,
            incoming.quantity,
            Some(incoming.price),
        );

        let filled = original_quantity - remaining;

        let status = if remaining == 0 {
            OrderStatus::Filled
        } else if filled == 0 {
            OrderStatus::Open
        } else {
            OrderStatus::PartiallyFilled
        };

        incoming.quantity = remaining;

        if remaining > 0 {
            self.insert_resting_order(incoming);
        }

        Ok(ExecutionReport {
            order_id,
            filled_quantity: filled,
            remaining_quantity: remaining,
            cancelled_quantity: 0,
            status,
            trades,
        })
    }

    pub fn submit_market(
        &mut self,
        id: u64,
        owner_id: u64,
        side: Side,
        quantity: u64,
    ) -> Result<ExecutionReport, BookError> {
        if self.order_index.contains_key(&id) {
            return Err(BookError::DuplicateOrderId);
        }

        if quantity == 0 {
            return Err(BookError::InvalidQuantity);
        }

        let (remaining, trades) = self.match_orders(id, owner_id, side, quantity, None);

        let status = if remaining == 0 {
            OrderStatus::Filled
        } else {
            OrderStatus::Cancelled
        };

        Ok(ExecutionReport {
            order_id: id,
            filled_quantity: quantity - remaining,
            remaining_quantity: remaining,
            cancelled_quantity: remaining,
            status,
            trades,
        })
    }

    fn match_orders(
        &mut self,
        order_id: u64,
        owner_id: u64,
        side: Side,
        quantity: u64,
        limit_price: Option<u64>,
    ) -> (u64, Vec<Trade>) {
        let mut remaining = quantity;
        let mut trades = Vec::new();

        while remaining > 0 {
            let best_price = match side {
                Side::Buy => self
                    .best_ask()
                    .filter(|price| limit_price.map_or(true, |limit| *price <= limit)),

                Side::Sell => self
                    .best_bid()
                    .filter(|price| limit_price.map_or(true, |limit| *price >= limit)),
            };

            let Some(price) = best_price else {
                break;
            };

            let opposite = match side {
                Side::Buy => &mut self.asks,
                Side::Sell => &mut self.bids,
            };

            let queue = opposite.get_mut(&price).expect("Price level must exist");

            let maker = queue.front_mut().expect("Price level must not be empty");

            let fill_quantity = remaining.min(maker.quantity);

            remaining -= fill_quantity;
            maker.quantity -= fill_quantity;

            let trade = Trade {
                maker_order_id: maker.id,
                taker_order_id: order_id,
                maker_owner_id: maker.owner_id,
                taker_owner_id: owner_id,
                taker_side: side,
                price,
                quantity: fill_quantity,
            };

            if maker.quantity == 0 {
                queue.pop_front();
                self.order_index.remove(&trade.maker_order_id);
            }

            if queue.is_empty() {
                opposite.remove(&price);
            }

            trades.push(trade);
        }

        (remaining, trades)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_book_invariants(book: &OrderBook) {
        let mut seen_ids = std::collections::HashSet::new();

        // 1. Check that the book is not crossed
        if let (Some(bid), Some(ask)) = (book.best_bid(), book.best_ask()) {
            assert!(bid < ask);
        }

        // 2. Check both sides of the order book
        for (side, levels) in [(Side::Buy, &book.bids), (Side::Sell, &book.asks)] {
            for (&price, queue) in levels {
                assert!(price > 0);

                // No empty price levels
                assert!(!queue.is_empty());

                for order in queue {
                    // No fully filled resting orders
                    assert!(order.quantity > 0);

                    // Correct price and side
                    assert_eq!(order.price, price);
                    assert_eq!(order.side, side);

                    // No duplicate active order IDs
                    assert!(seen_ids.insert(order.id));

                    // Correct index entry
                    assert_eq!(book.order_index.get(&order.id), Some(&(side, price)));
                }
            }
        }

        // 3. No extra or stale index entries
        assert_eq!(seen_ids.len(), book.order_index.len());
    }

    #[test]
    fn test_limit_price_protection() {
        let mut book = OrderBook::new();

        book.submit_limit(BookOrder {
            id: 1,
            owner_id: 101,
            side: Side::Sell,
            price: 105,
            quantity: 20,
        })
        .unwrap();

        let report = book
            .submit_limit(BookOrder {
                id: 2,
                owner_id: 102,
                side: Side::Buy,
                price: 104,
                quantity: 10,
            })
            .unwrap();

        assert_eq!(report.filled_quantity, 0);
        assert_eq!(report.remaining_quantity, 10);
        assert_eq!(report.status, OrderStatus::Open);
        assert!(report.trades.is_empty());

        assert_eq!(book.best_bid(), Some(104));
        assert_eq!(book.best_ask(), Some(105));

        assert_book_invariants(&book);
    }
    #[test]
    fn test_quantity_conservation() {
        let mut book = OrderBook::new();

        for (id, price, quantity) in [(1, 100, 20), (2, 101, 30), (3, 102, 15)] {
            book.submit_limit(BookOrder {
                id,
                owner_id: 100 + id,
                side: Side::Sell,
                price,
                quantity,
            })
            .unwrap();
        }

        let original_quantity = 100;

        let report = book
            .submit_limit(BookOrder {
                id: 4,
                owner_id: 104,
                side: Side::Buy,
                price: 105,
                quantity: original_quantity,
            })
            .unwrap();

        let total_traded: u64 = report.trades.iter().map(|trade| trade.quantity).sum();

        assert_eq!(total_traded, 65);
        assert_eq!(report.filled_quantity, 65);
        assert_eq!(report.remaining_quantity, 35);

        assert_eq!(
            original_quantity,
            report.filled_quantity + report.remaining_quantity
        );

        assert_eq!(total_traded, report.filled_quantity);

        assert_eq!(report.status, OrderStatus::PartiallyFilled);

        assert_eq!(book.find_order(4).unwrap().quantity, 35);

        assert!(book.asks.is_empty());

        assert_book_invariants(&book);
    }

    #[test]
    fn test_partial_fill_preserves_fifo() {
        let mut book = OrderBook::new();

        for id in 1..=3 {
            book.submit_limit(BookOrder {
                id,
                owner_id: 100 + id,
                side: Side::Sell,
                price: 100,
                quantity: 50,
            })
            .unwrap();
        }

        book.submit_limit(BookOrder {
            id: 4,
            owner_id: 104,
            side: Side::Buy,
            price: 100,
            quantity: 20,
        })
        .unwrap();

        let queue = book.asks.get(&100).unwrap();

        assert_eq!(queue[0].id, 1);
        assert_eq!(queue[0].quantity, 30);

        assert_eq!(queue[1].id, 2);
        assert_eq!(queue[2].id, 3);

        // Another buyer arrives
        let report = book
            .submit_limit(BookOrder {
                id: 5,
                owner_id: 105,
                side: Side::Buy,
                price: 100,
                quantity: 40,
            })
            .unwrap();

        assert_eq!(report.trades.len(), 2);

        assert_eq!(report.trades[0].maker_order_id, 1);
        assert_eq!(report.trades[0].quantity, 30);

        assert_eq!(report.trades[1].maker_order_id, 2);
        assert_eq!(report.trades[1].quantity, 10);

        assert!(book.find_order(1).is_none());

        assert_book_invariants(&book);
    }

    #[test]
    fn test_sell_price_priority() {
        let mut book = OrderBook::new();

        for (id, price) in [(1, 100), (2, 105), (3, 103)] {
            book.submit_limit(BookOrder {
                id,
                owner_id: 100 + id,
                side: Side::Buy,
                price,
                quantity: 10,
            })
            .unwrap();
        }

        let report = book
            .submit_limit(BookOrder {
                id: 4,
                owner_id: 104,
                side: Side::Sell,
                price: 100,
                quantity: 25,
            })
            .unwrap();

        assert_eq!(report.trades.len(), 3);

        assert_eq!(report.trades[0].price, 105);
        assert_eq!(report.trades[1].price, 103);
        assert_eq!(report.trades[2].price, 100);

        assert_eq!(report.filled_quantity, 25);
        assert_eq!(report.status, OrderStatus::Filled);

        assert_eq!(book.find_order(1).unwrap().quantity, 5);

        assert_book_invariants(&book);
    }

    #[test]
    fn test_invalid_order_preserves_book() {
        let mut book = OrderBook::new();

        book.submit_limit(BookOrder {
            id: 1,
            owner_id: 101,
            side: Side::Sell,
            price: 100,
            quantity: 50,
        })
        .unwrap();

        let result = book.submit_limit(BookOrder {
            id: 1,
            owner_id: 102,
            side: Side::Buy,
            price: 105,
            quantity: 20,
        });

        assert!(matches!(result, Err(BookError::DuplicateOrderId)));

        let result = book.submit_limit(BookOrder {
            id: 2,
            owner_id: 102,
            side: Side::Buy,
            price: 105,
            quantity: 0,
        });

        assert!(matches!(result, Err(BookError::InvalidQuantity)));

        // Original order remains unchanged
        assert_eq!(book.find_order(1).unwrap().quantity, 50);

        assert_eq!(book.order_index.len(), 1);
        assert_eq!(book.best_ask(), Some(100));
        assert_eq!(book.best_bid(), None);

        assert_book_invariants(&book);
    }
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
            owner_id: 101,
            side: Side::Buy,
            price: 100,
            quantity: 10,
        })
        .unwrap();

        book.add_order(BookOrder {
            id: 2,
            owner_id: 102,
            side: Side::Buy,
            price: 102,
            quantity: 20,
        })
        .unwrap();

        book.add_order(BookOrder {
            id: 3,
            owner_id: 103,
            side: Side::Sell,
            price: 105,
            quantity: 15,
        })
        .unwrap();

        assert_eq!(book.best_bid(), Some(102));
        assert_eq!(book.best_ask(), Some(105));
    }

    #[test]
    fn test_fifo_priority() {
        let mut book = OrderBook::new();

        for id in 1..=3 {
            book.add_order(BookOrder {
                id,
                owner_id: 100 + id,
                side: Side::Buy,
                price: 100,
                quantity: 10,
            })
            .unwrap();
        }

        let queue = book.bids.get(&100).unwrap();

        assert_eq!(queue.len(), 3);
        assert_eq!(queue[0].id, 1);
        assert_eq!(queue[1].id, 2);
        assert_eq!(queue[2].id, 3);
    }

    #[test]
    fn test_find_and_cancel_order() {
        let mut book = OrderBook::new();

        book.add_order(BookOrder {
            id: 1,
            owner_id: 101,
            side: Side::Buy,
            price: 100,
            quantity: 10,
        })
        .unwrap();

        book.add_order(BookOrder {
            id: 2,
            owner_id: 102,
            side: Side::Buy,
            price: 102,
            quantity: 20,
        })
        .unwrap();

        assert_eq!(book.best_bid(), Some(102));

        let order = book.find_order(2).unwrap();
        assert_eq!(order.quantity, 20);

        let cancelled = book.cancel_order(2, 102).unwrap();

        assert_eq!(cancelled.id, 2);
        assert!(book.find_order(2).is_none());
        assert!(!book.bids.contains_key(&102));
        assert_eq!(book.best_bid(), Some(100));

        assert!(matches!(
            book.cancel_order(999, 101),
            Err(BookError::OrderNotFound)
        ));
    }

    #[test]
    fn test_same_price_different_users() {
        let mut book = OrderBook::new();

        // User A
        book.add_order(BookOrder {
            id: 1,
            owner_id: 101,
            side: Side::Buy,
            price: 100,
            quantity: 10,
        })
        .unwrap();

        // User B
        book.add_order(BookOrder {
            id: 2,
            owner_id: 102,
            side: Side::Buy,
            price: 100,
            quantity: 100,
        })
        .unwrap();

        // User A cancels their own order
        let cancelled = book.cancel_order(1, 101).unwrap();

        assert_eq!(cancelled.quantity, 10);
        assert!(book.find_order(1).is_none());

        // User B's order must remain unchanged
        let remaining = book.find_order(2).unwrap();

        assert_eq!(remaining.owner_id, 102);
        assert_eq!(remaining.quantity, 100);
        assert_eq!(book.best_bid(), Some(100));
        assert_eq!(book.bids.get(&100).unwrap().len(), 1);
    }

    #[test]
    fn test_unauthorized_cancellation() {
        let mut book = OrderBook::new();

        book.add_order(BookOrder {
            id: 1,
            owner_id: 101,
            side: Side::Buy,
            price: 100,
            quantity: 10,
        })
        .unwrap();

        // User 102 attempts to cancel User 101's order
        let result = book.cancel_order(1, 102);

        assert!(matches!(result, Err(BookError::Unauthorized)));

        // The order must still exist
        assert!(book.find_order(1).is_some());
        assert_eq!(book.order_index.len(), 1);
        assert_eq!(book.best_bid(), Some(100));
    }

    #[test]
    fn test_duplicate_order_id() {
        let mut book = OrderBook::new();

        book.add_order(BookOrder {
            id: 1,
            owner_id: 101,
            side: Side::Buy,
            price: 100,
            quantity: 10,
        })
        .unwrap();

        let result = book.add_order(BookOrder {
            id: 1,
            owner_id: 102,
            side: Side::Sell,
            price: 105,
            quantity: 20,
        });

        assert_eq!(result, Err(BookError::DuplicateOrderId));

        assert_eq!(book.order_index.len(), 1);
        assert_eq!(book.best_bid(), Some(100));
        assert_eq!(book.best_ask(), None);
    }

    #[test]
    fn test_invalid_orders() {
        let mut book = OrderBook::new();

        let result = book.add_order(BookOrder {
            id: 1,
            owner_id: 101,
            side: Side::Buy,
            price: 0,
            quantity: 10,
        });

        assert_eq!(result, Err(BookError::InvalidPrice));

        let result = book.add_order(BookOrder {
            id: 2,
            owner_id: 101,
            side: Side::Buy,
            price: 100,
            quantity: 0,
        });

        assert_eq!(result, Err(BookError::InvalidQuantity));

        assert!(book.order_index.is_empty());
    }

    #[test]
    fn test_cancel_sell_order() {
        let mut book = OrderBook::new();

        book.add_order(BookOrder {
            id: 1,
            owner_id: 101,
            side: Side::Sell,
            price: 105,
            quantity: 10,
        })
        .unwrap();

        book.cancel_order(1, 101).unwrap();

        assert_eq!(book.best_ask(), None);
        assert!(book.asks.is_empty());
        assert!(book.order_index.is_empty());
    }

    #[test]
    fn test_orderbook_depth() {
        let mut book = OrderBook::new();

        book.add_order(BookOrder {
            id: 1,
            owner_id: 101,
            side: Side::Buy,
            price: 100,
            quantity: 10,
        })
        .unwrap();

        book.add_order(BookOrder {
            id: 2,
            owner_id: 102,
            side: Side::Buy,
            price: 100,
            quantity: 25,
        })
        .unwrap();

        book.add_order(BookOrder {
            id: 3,
            owner_id: 103,
            side: Side::Buy,
            price: 99,
            quantity: 20,
        })
        .unwrap();

        let depth = book.bid_depth(2);

        assert_eq!(depth.len(), 2);

        assert_eq!(depth[0].price, 100);
        assert_eq!(depth[0].quantity, 35);
        assert_eq!(depth[0].order_count, 2);

        assert_eq!(depth[1].price, 99);
        assert_eq!(depth[1].quantity, 20);
    }

    #[test]
    fn test_snapshot() {
        let mut book = OrderBook::new();

        book.add_order(BookOrder {
            id: 1,
            owner_id: 101,
            side: Side::Buy,
            price: 100,
            quantity: 10,
        })
        .unwrap();

        book.add_order(BookOrder {
            id: 2,
            owner_id: 102,
            side: Side::Sell,
            price: 105,
            quantity: 20,
        })
        .unwrap();

        let snapshot = book.snapshot(5);

        assert_eq!(snapshot.best_bid, Some(100));
        assert_eq!(snapshot.best_ask, Some(105));

        assert_eq!(snapshot.bids.len(), 1);
        assert_eq!(snapshot.asks.len(), 1);

        assert_eq!(snapshot.bids[0].quantity, 10);
        assert_eq!(snapshot.asks[0].quantity, 20);
    }

    #[test]
    fn test_depth_limit() {
        let mut book = OrderBook::new();

        for id in 1..=10 {
            book.add_order(BookOrder {
                id,
                owner_id: 101,
                side: Side::Buy,
                price: 90 + id,
                quantity: 10,
            })
            .unwrap();
        }

        assert_eq!(book.bid_depth(3).len(), 3);
        assert_eq!(book.bid_depth(3)[0].price, 100);
        assert_eq!(book.bid_depth(3)[2].price, 98);

        assert!(book.bid_depth(0).is_empty());
    }

    #[test]
    fn test_ask_depth_ordering() {
        let mut book = OrderBook::new();

        for price in [105, 103, 104] {
            book.add_order(BookOrder {
                id: price,
                owner_id: 101,
                side: Side::Sell,
                price,
                quantity: 10,
            })
            .unwrap();
        }

        let depth = book.ask_depth(2);

        assert_eq!(depth[0].price, 103);
        assert_eq!(depth[1].price, 104);
    }

    #[test]
    fn test_full_fill() {
        let mut book = OrderBook::new();

        book.add_order(BookOrder {
            id: 1,
            owner_id: 101,
            side: Side::Sell,
            price: 100,
            quantity: 10,
        })
        .unwrap();

        let report = book
            .submit_limit(BookOrder {
                id: 2,
                owner_id: 102,
                side: Side::Buy,
                price: 105,
                quantity: 10,
            })
            .unwrap();

        assert_eq!(report.filled_quantity, 10);
        assert_eq!(report.remaining_quantity, 0);

        assert_eq!(report.trades.len(), 1);
        assert_eq!(report.trades[0].price, 100);
        assert_eq!(report.trades[0].quantity, 10);

        assert!(book.find_order(1).is_none());
        assert!(book.find_order(2).is_none());

        assert_eq!(book.best_bid(), None);
        assert_eq!(book.best_ask(), None);

        assert!(book.order_index.is_empty());
    }

    #[test]
    fn test_partial_fill() {
        let mut book = OrderBook::new();

        book.add_order(BookOrder {
            id: 1,
            owner_id: 101,
            side: Side::Sell,
            price: 100,
            quantity: 50,
        })
        .unwrap();

        let report = book
            .submit_limit(BookOrder {
                id: 2,
                owner_id: 102,
                side: Side::Buy,
                price: 105,
                quantity: 20,
            })
            .unwrap();

        assert_eq!(report.filled_quantity, 20);
        assert_eq!(report.remaining_quantity, 0);

        assert_eq!(book.find_order(1).unwrap().quantity, 30);

        assert_eq!(book.best_ask(), Some(100));
        assert!(book.find_order(2).is_none());
    }

    #[test]
    fn test_multiple_matches() {
        let mut book = OrderBook::new();

        for (id, price, quantity) in [(1, 102, 20), (2, 100, 10), (3, 100, 15)] {
            book.add_order(BookOrder {
                id,
                owner_id: 100 + id,
                side: Side::Sell,
                price,
                quantity,
            })
            .unwrap();
        }

        let report = book
            .submit_limit(BookOrder {
                id: 4,
                owner_id: 104,
                side: Side::Buy,
                price: 103,
                quantity: 30,
            })
            .unwrap();

        assert_eq!(report.trades.len(), 3);

        // Better prices execute first.
        // At the same price, older orders execute first.
        assert_eq!(report.trades[0].maker_order_id, 2);
        assert_eq!(report.trades[1].maker_order_id, 3);
        assert_eq!(report.trades[2].maker_order_id, 1);

        assert_eq!(report.filled_quantity, 30);
        assert_eq!(report.remaining_quantity, 0);

        assert_eq!(book.find_order(1).unwrap().quantity, 15);

        assert!(book.find_order(2).is_none());
        assert!(book.find_order(3).is_none());
    }

    #[test]
    fn test_sell_with_remaining_quantity() {
        let mut book = OrderBook::new();

        book.add_order(BookOrder {
            id: 1,
            owner_id: 101,
            side: Side::Buy,
            price: 105,
            quantity: 10,
        })
        .unwrap();

        let report = book
            .submit_limit(BookOrder {
                id: 2,
                owner_id: 102,
                side: Side::Sell,
                price: 100,
                quantity: 30,
            })
            .unwrap();

        assert_eq!(report.filled_quantity, 10);
        assert_eq!(report.remaining_quantity, 20);

        assert_eq!(report.trades[0].price, 105);

        assert_eq!(book.best_bid(), None);
        assert_eq!(book.best_ask(), Some(100));

        assert_eq!(book.find_order(2).unwrap().quantity, 20);
    }

    #[test]
    fn test_market_buy() {
        let mut book = OrderBook::new();

        for (id, price, quantity) in [(1, 100, 10), (2, 102, 20), (3, 105, 30)] {
            book.add_order(BookOrder {
                id,
                owner_id: 100 + id,
                side: Side::Sell,
                price,
                quantity,
            })
            .unwrap();
        }

        let report = book.submit_market(4, 104, Side::Buy, 50).unwrap();

        assert_eq!(report.filled_quantity, 50);
        assert_eq!(report.remaining_quantity, 0);
        assert_eq!(report.cancelled_quantity, 0);
        assert_eq!(report.status, OrderStatus::Filled);

        assert_eq!(report.trades.len(), 3);

        assert_eq!(report.trades[0].price, 100);
        assert_eq!(report.trades[1].price, 102);
        assert_eq!(report.trades[2].price, 105);

        assert_eq!(book.find_order(3).unwrap().quantity, 10);

        assert!(book.find_order(4).is_none());
    }

    #[test]
    fn test_market_insufficient_liquidity() {
        let mut book = OrderBook::new();

        book.add_order(BookOrder {
            id: 1,
            owner_id: 101,
            side: Side::Buy,
            price: 100,
            quantity: 30,
        })
        .unwrap();

        let report = book.submit_market(2, 102, Side::Sell, 100).unwrap();

        assert_eq!(report.filled_quantity, 30);
        assert_eq!(report.remaining_quantity, 70);
        assert_eq!(report.cancelled_quantity, 70);

        assert_eq!(report.status, OrderStatus::Cancelled);

        assert!(book.find_order(2).is_none());
        assert!(book.order_index.is_empty());

        assert_eq!(book.best_bid(), None);
        assert_eq!(book.best_ask(), None);
    }

    #[test]
    fn test_market_empty_book() {
        let mut book = OrderBook::new();

        let report = book.submit_market(1, 101, Side::Buy, 100).unwrap();

        assert_eq!(report.filled_quantity, 0);
        assert_eq!(report.remaining_quantity, 100);
        assert_eq!(report.cancelled_quantity, 100);

        assert_eq!(report.status, OrderStatus::Cancelled);

        assert!(report.trades.is_empty());
        assert!(book.order_index.is_empty());
    }
}
