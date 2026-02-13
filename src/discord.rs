use serde::{Deserialize, Serialize};
use tungstenite::{WebSocket, connect, stream::MaybeTlsStream};
use url::Url;

#[derive(Debug, Serialize, Deserialize)]
pub struct Payload {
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

#[derive(Serialize)]
pub struct Assets {
    large_image: String,
    large_text: String,
    small_image: String,
    small_text: String,
}

#[derive(Serialize)]
pub struct Activity {
    application_id: String,
    details: String,
    state: Option<String>,
    assets: Assets,
}

#[derive(Serialize)]
pub struct Args {
    pid: Option<u32>,
    activity: Activity,
}

#[derive(Serialize)]
struct Command {
    cmd: String,
    args: Args,
    nonce: String,
}

#[derive(Debug)]
pub struct DiscordClient {
    socket: WebSocket<MaybeTlsStream<std::net::TcpStream>>,
}

impl DiscordClient {
    pub fn new(url: &str) -> Self {
        let url = Url::parse(url).unwrap();
        let (mut socket, _) = connect(url.as_str()).expect("Failed to connect to websocket");
        println!("Successfully connected to Discord RPC service.");

        let connect_res = socket.read().expect("Failed to read connect message");

        let json: Payload = serde_json::from_str(&connect_res.to_string()).unwrap();

        if json.evt != "READY" {
            panic!("Unexpected event: {}", json.evt);
        }

        DiscordClient { socket }
    }

    pub fn set_activity(&mut self, app_name: &str) {
        let command = Command {
            cmd: "SET_ACTIVITY".to_string(),
            args: Args {
                pid: None,
                activity: Activity {
                    application_id: "1388287807533092985".to_string(),
                    details: format!("In {}", app_name),
                    state: None,
                    assets: Assets {
                        large_image: "large_image_key".to_string(),
                        large_text: "Large image tooltip".to_string(),
                        small_image: "small_image_key".to_string(),
                        small_text: "Small image tooltip".to_string(),
                    },
                },
            },
            nonce: "activity-update".to_string(),
        };

        let json = serde_json::to_string(&command).expect("Failed to serialize command");

        self.socket
            .send(tungstenite::Message::Text(json.into()))
            .expect("Failed to send message");

        println!("Activity set successfully");
    }
}
