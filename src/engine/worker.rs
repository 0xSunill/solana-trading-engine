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


pub async fn run_engine(
    mut receiver: mpsc::Receiver<EngineCommand>,
) {
    let mut book = OrderBook::new();

    while let Some(command) = receiver.recv().await {
        match command {
            EngineCommand::SubmitLimit {
                order,
                reply,
            } => {
                let result = book.submit_limit(order);

                let _ = reply.send(result);
            }

            EngineCommand::SubmitMarket {
                id,
                owner_id,
                side,
                quantity,
                reply,
            } => {
                let result = book.submit_market(
                    id,
                    owner_id,
                    side,
                    quantity,
                );

                let _ = reply.send(result);
            }

            EngineCommand::CancelOrder {
                id,
                requester_id,
                reply,
            } => {
                let result = book.cancel_order(
                    id,
                    requester_id,
                );

                let _ = reply.send(result);
            }

            EngineCommand::GetSnapshot {
                limit,
                reply,
            } => {
                let snapshot = book.snapshot(limit);

                let _ = reply.send(snapshot);
            }
        }
    }
}


pub fn start_engine() -> mpsc::Sender<EngineCommand> {
    let (sender, receiver) = mpsc::channel(1024);

    tokio::spawn(run_engine(receiver));

    sender
}