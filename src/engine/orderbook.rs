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
        let best_bid = self.bids.last_key_value()
        .map(|(price, _)| *price);
    }

    pub fn best_ask(&self) -> Option<u64> {
        // Return the lowest selling price
       let best_ask = self.asks.first_key_value()
       .map(|(price, _)| *price);
    }
}