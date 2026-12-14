use tokio::sync::{mpsc, oneshot};

use super::orderbook::{
    BookOrder,
    BookError,
    OrderBook,
    ExecutionReport,
    OrderBookSnapshot,
    Side,
};


pub enum EngineCommand {
    SubmitLimit {
        order: BookOrder,
        reply: oneshot::Sender<
            Result<ExecutionReport, BookError>
        >,
    },

    SubmitMarket {
        id: u64,
        owner_id: u64,
        side: Side,
        quantity: u64,
        reply: oneshot::Sender<
            Result<ExecutionReport, BookError>
        >,
    },

    CancelOrder {
        id: u64,
        requester_id: u64,
        reply: oneshot::Sender<
            Result<BookOrder, BookError>
        >,
    },

    GetSnapshot {
        limit: usize,
        reply: oneshot::Sender<OrderBookSnapshot>,
    },
}