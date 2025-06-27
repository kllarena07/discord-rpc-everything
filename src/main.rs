use futures_util::StreamExt;
use tokio_tungstenite::connect_async;

#[tokio::main]
async fn main() {
    let url = "ws://127.0.0.1:6463";

    println!("Connecting to {}", url);
    let (ws_stream, _) = connect_async(url).await.expect("Failed to connect");
    println!("Successfully connected to Discord RPC service.");

    let (mut write, mut read) = ws_stream.split();

    let connect_response = match read.next().await {
        Some(Ok(message)) => message,
        Some(Err(e)) => panic!("Failed to read message: {}", e),
        None => panic!("Stream ended unexpectedly"),
    };

    println!("{}", connect_response);
}
