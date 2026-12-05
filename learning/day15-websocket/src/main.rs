use futures_util::{SinkExt, StreamExt};

use tokio_tungstenite::{connect_async, tungstenite::Message};

#[tokio::main]
async fn main() {
    rustls::crypto::ring::default_provider()
        .install_default()
        .expect("Failed to install crypto provider");

    // 1. Binance WebSocket URL
    let url = "wss://stream.binance.com:9443/ws";

    // 2. Establish connection
    let (ws_stream, _) = connect_async(url).await.unwrap();

    println!("Connected to Binance!");

    // 3. Split connection
    let (mut write, mut read) = ws_stream.split();

    // 4. Create subscription request
    let subscription = r#"{
        "method": "SUBSCRIBE",
        "params": ["solusdt@bookTicker"],
        "id": 1
    }"#;

    // 5. Send request to Binance
    write
        .send(Message::Text(subscription.to_string()))
        .await
        .unwrap();

    println!("Subscribed to SOL/USDT!");

    // 6. Continuously receive messages
    loop {
        match read.next().await {
            Some(Ok(Message::Text(text))) => {
                println!("{}", text);
            }

            Some(Ok(Message::Ping(data))) => {
                println!("Ping received");

                if write.send(Message::Pong(data)).await.is_err() {
                    break;
                }
            }

            Some(Ok(Message::Close(_))) => {
                println!("Connection closed");
                break;
            }

            Some(Err(e)) => {
                println!("Error: {}", e);
                break;
            }

            None => {
                println!("Stream ended");
                break;
            }

            _ => {}
        }
    }
}
