use std::collections::BTreeMap;

use crate::maker::{BookOrder, PriceLevel};
use crate::matching::match_order;
use crate::types::{MatchResult, OrderBookError, OrderKind, OrderRequest, RestingOrder, Side};

/// A price-time-priority book with independent FIFO queues at every price.
///
/// Matching walks through every eligible price level, so a taker can fill
/// against several makers at several prices in one submission.
#[derive(Debug, Clone)]
pub struct OrderBook {
    tick_size: u64,
    bids: BTreeMap<u64, PriceLevel>,
    asks: BTreeMap<u64, PriceLevel>,
}

impl OrderBook {
    pub fn new(tick_size: u64) -> Self {
        Self {
            tick_size: tick_size.max(1),
            bids: BTreeMap::new(),
            asks: BTreeMap::new(),
        }
    }

    pub fn submit(&mut self, request: OrderRequest) -> Result<MatchResult, OrderBookError> {
        self.validate(&request)?;
        Ok(match_order(self, request))
    }

    pub fn snapshot(&self) -> Vec<RestingOrder> {
        let mut result = Vec::new();
        append_levels(&mut result, &self.bids, Side::Bid, true);
        append_levels(&mut result, &self.asks, Side::Ask, false);
        result
    }

    pub fn best_bid(&self) -> Option<u64> {
        self.bids.keys().next_back().copied()
    }

    pub fn best_ask(&self) -> Option<u64> {
        self.asks.keys().next().copied()
    }

    fn validate(&self, request: &OrderRequest) -> Result<(), OrderBookError> {
        if request.id.trim().is_empty() {
            return Err(OrderBookError::EmptyOrderId);
        }
        if request.quantity == 0 {
            return Err(OrderBookError::ZeroQuantity);
        }
        if let OrderKind::Limit { price } = request.kind
            && (price == 0 || price % self.tick_size != 0)
        {
            return Err(OrderBookError::InvalidPrice {
                price,
                tick_size: self.tick_size,
            });
        }
        if self.snapshot().iter().any(|order| order.id == request.id) {
            return Err(OrderBookError::DuplicateOrderId(request.id.clone()));
        }
        Ok(())
    }

    pub(crate) fn best_opposite_price(&self, side: Side) -> Option<u64> {
        match side {
            Side::Bid => self.asks.keys().next().copied(),
            Side::Ask => self.bids.keys().next_back().copied(),
        }
    }

    pub(crate) fn opposite_level_mut(&mut self, side: Side, price: u64) -> Option<&mut PriceLevel> {
        match side {
            Side::Bid => self.asks.get_mut(&price),
            Side::Ask => self.bids.get_mut(&price),
        }
    }

    pub(crate) fn remove_opposite_level(&mut self, side: Side, price: u64) {
        match side {
            Side::Bid => {
                self.asks.remove(&price);
            }
            Side::Ask => {
                self.bids.remove(&price);
            }
        }
    }

    pub(crate) fn add_resting(&mut self, request: &OrderRequest, price: u64, quantity: u64) {
        let levels = match request.side {
            Side::Bid => &mut self.bids,
            Side::Ask => &mut self.asks,
        };
        levels.entry(price).or_default().push_back(BookOrder {
            id: request.id.clone(),
            remaining: quantity,
        });
    }
}

fn append_levels(
    output: &mut Vec<RestingOrder>,
    levels: &BTreeMap<u64, PriceLevel>,
    side: Side,
    descending: bool,
) {
    let prices: Box<dyn Iterator<Item = (&u64, &PriceLevel)>> = if descending {
        Box::new(levels.iter().rev())
    } else {
        Box::new(levels.iter())
    };
    for (&price, queue) in prices {
        for order in queue {
            output.push(RestingOrder {
                id: order.id.clone(),
                side,
                price,
                remaining: order.remaining,
            });
        }
    }
}
