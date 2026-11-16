use std::collections::VecDeque;

#[derive(Debug, Clone)]
pub(crate) struct BookOrder {
    pub id: String,
    pub remaining: u64,
}

pub(crate) type PriceLevel = VecDeque<BookOrder>;
