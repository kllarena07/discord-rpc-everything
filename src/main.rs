use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use tokio_tungstenite::connect_async;

#[derive(Debug, Serialize, Deserialize)]
struct Payload {
    cmd: String,
    data: Data,
    evt: String,
    nonce: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
struct Data {
    v: u8,
    config: Config,
    user: User,
}

#[derive(Debug, Serialize, Deserialize)]
struct Config {
    cdn_host: String,
    api_endpoint: String,
    environment: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct User {
    id: String,
    username: String,
    discriminator: String,
    global_name: String,
    avatar: String,
    avatar_decoration_data: Option<serde_json::Value>,
    bot: bool,
    flags: u32,
    premium_type: u8,
}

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

    let json: Payload = serde_json::from_str(&connect_response.to_string()).unwrap();

    if json.evt == "READY" {
        println!("Ready!");
    } else {
        println!("Unexpected event: {}", json.evt);
    }
}
