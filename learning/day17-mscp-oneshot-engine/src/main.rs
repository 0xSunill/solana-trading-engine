use tokio::sync::{mpsc, oneshot};

enum Command {
    Add {
        a: u64,
        b: u64,
        reply: oneshot::Sender<u64>,
    },
}

async fn worker(mut rx: mpsc::Receiver<Command>) {
    while let Some(command) = rx.recv().await {
        match command {
            Command::Add { a, b, reply } => {
                let result = a + b;

                let _ = reply.send(result);
            }
        }
    }
}

#[tokio::main]
async fn main() {
    let (tx, rx) = mpsc::channel(10);

    tokio::spawn(worker(rx));

    let (reply_tx, reply_rx) = oneshot::channel();

    tx.send(Command::Add {
        a: 10,
        b: 20,
        reply: reply_tx,
    }).await.ok().unwrap();

    let result = reply_rx.await.unwrap();

    println!("Result: {}", result);
}

// use tokio::sync::{mpsc, oneshot};

// enum Command {
//     add {
//         a: u64,
//         b: u64,
//         reply: oneshot::Sender<u64>,
//     },
//     subtract {
//         a: u64,
//         b: u64,
//         reply: oneshot::Sender<u64>,
//     },
//     multiply {
//         a: u64,
//         b: u64,
//         reply: oneshot::Sender<u64>,
//     },
//     devide{
//          a:u64,
//       b:u64,
//       reply:oneshot::Sender<u64>,
//     }
// }

// async fn worker(mut rx: mpsc::Receiver<Command>) {
//     while let Some(command) = rx.recv().await {
//         match command {
//             Command::add { a, b, reply } => {
//                 let result = a + b;
//                 let _ = reply.send(result);
//             }
//         }
//     }
// }

// #[tokio::main]
// async fn main() {
//     let (tx, rx) = mpsc::channel(10);

//     let (reply_tx, reply_rx) = oneshot::channel();
//     tokio::spawn(worker(rx));

//     tx.send(Command::add {
//         a: 80,
//         b: 39,
//         reply: reply_tx,
//     })
//     .await
//     .ok()
//     .unwrap();

//     let result = reply_rx.await.unwrap();

//     println!("result is {}", result);
// }
