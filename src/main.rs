use futures_util::{SinkExt, StreamExt};
use serde::{Deserialize, Serialize};
use tokio_tungstenite::connect_async;
use tokio_tungstenite::tungstenite::Message;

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

#[derive(Serialize)]
struct Assets {
    large_image: String,
    large_text: String,
    small_image: String,
    small_text: String,
}

#[derive(Serialize)]
struct Activity {
    application_id: String,
    details: String,
    state: String,
    assets: Assets,
}

#[derive(Serialize)]
struct Args {
    pid: u32,
    activity: Activity,
}

#[derive(Serialize)]
struct Command {
    cmd: String,
    args: Args,
    nonce: String,
}

use objc2::runtime::*;
use objc2::*;
use objc2_app_kit::*;
use objc2_foundation::*;

struct FrontmostAppDetector;

type NotificationCallback = fn(&mut NSNotification);

impl FrontmostAppDetector {
    fn init(callback: NotificationCallback) {
        static mut CALLBACK: Option<NotificationCallback> = None;
        unsafe {
            CALLBACK = Some(callback);
        }

        let mut builder = ClassBuilder::new(c"AppObserver", NSObject::class())
            .expect("a class with name AppObserver likely already exists.");

        unsafe extern "C" fn init(this: *mut AnyObject, _sel: Sel) -> *mut AnyObject {
            let this: *mut AnyObject = msg_send![super(this, NSObject::class()), init];
            this
        }

        unsafe extern "C" fn application_activated(
            _this: *mut AnyObject,
            _sel: Sel,
            notification: *mut NSNotification,
        ) {
            unsafe {
                let dereference_notif: &mut NSNotification = &mut *notification;
                if let Some(callback) = CALLBACK {
                    callback(dereference_notif);
                }
            }
        }

        unsafe {
            builder.add_method(
                sel!(init),
                init as unsafe extern "C" fn(*mut AnyObject, Sel) -> *mut AnyObject,
            );
            builder.add_method(
                sel!(applicationActivated:),
                application_activated
                    as unsafe extern "C" fn(*mut AnyObject, Sel, *mut NSNotification),
            );
        }

        let app_observer_class = builder.register();

        unsafe {
            let observer: *mut AnyObject = msg_send![app_observer_class, alloc];
            let observer: *mut AnyObject = msg_send![observer, init];

            let workspace = NSWorkspace::sharedWorkspace();
            let notification_center = workspace.notificationCenter();

            notification_center.addObserver_selector_name_object(
                &*(observer as *const AnyObject),
                sel!(applicationActivated:),
                Some(NSWorkspaceDidActivateApplicationNotification),
                None,
            );
        }
    }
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
        println!("Attempting to set activity");

        let command = Command {
            cmd: "SET_ACTIVITY".to_string(),
            args: Args {
                pid: 12345,
                activity: Activity {
                    application_id: "1388287807533092985".to_string(),
                    details: "In ...".to_string(),
                    state: "Working on ...".to_string(),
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

        write
            .send(Message::Text(json.into()))
            .await
            .expect("Failed to send message");
    } else {
        println!("Unexpected event: {}", json.evt);
    }

    fn handle_app_change(notification: &mut NSNotification) {
        unsafe {
            let user_info = &*notification.userInfo().expect("User info returned None");
            let object = &*user_info
                .objectForKey(NSWorkspaceApplicationKey)
                .expect("Error getting NSWorkspaceApplicationKey Value");
            let key_value: &NSRunningApplication = object
                .downcast_ref::<NSRunningApplication>()
                .expect("Value is not an NSRunningApplication");
            println!(
                "Application activated: {:?}",
                key_value
                    .localizedName()
                    .expect("Failed to capture application localizedName")
            );

            let command = Command {
                cmd: "SET_ACTIVITY".to_string(),
                args: Args {
                    pid: 12345,
                    activity: Activity {
                        application_id: "1388287807533092985".to_string(),
                        details: "In ...".to_string(),
                        state: "Working on ...".to_string(),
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

            write
                .send(Message::Text(json.into()))
                .await
                .expect("Failed to send message");
        }
    }

    FrontmostAppDetector::init(handle_app_change);

    unsafe {
        let current_run_loop = NSRunLoop::currentRunLoop();
        current_run_loop.run();
    }
}
