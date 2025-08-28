use objc2::runtime::*;
use objc2::*;
use objc2_app_kit::*;
use objc2_foundation::*;
use serde::{Deserialize, Serialize};
use std::sync::Mutex;
use tungstenite::{Message, connect};
use url::Url;

struct FrontmostAppDetector;

impl FrontmostAppDetector {
    fn init<F>(callback: F)
    where
        F: Fn(&mut NSNotification) + Send + 'static,
    {
        static CALLBACK: Mutex<Option<Box<dyn Fn(&mut NSNotification) + Send + 'static>>> =
            Mutex::new(None);
        CALLBACK.lock().unwrap().replace(Box::new(callback));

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
                if let Some(callback_box) = CALLBACK.lock().unwrap().as_mut() {
                    (*callback_box)(dereference_notif);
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

fn main() {
    let url = Url::parse("ws://127.0.0.1:6463").unwrap();

    println!("Connecting to {}", url);
    let (socket, _response) = connect(url.as_str()).expect("Failed to connect");
    let socket = std::sync::Arc::new(std::sync::Mutex::new(socket));
    println!("Successfully connected to Discord RPC service.");

    // Read the initial READY message
    let connect_response = socket
        .lock()
        .unwrap()
        .read()
        .expect("Failed to read message");

    let json: Payload = serde_json::from_str(&connect_response.to_string()).unwrap();

    if json.evt == "READY" {
        println!("Attempting to set activity");

        let command = Command {
            cmd: "SET_ACTIVITY".to_string(),
            args: Args {
                pid: 12345,
                activity: Activity {
                    application_id: "1388287807533092985".to_string(),
                    details: "Getting freaky".to_string(),
                    state: "With your mom.".to_string(),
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

        socket
            .lock()
            .unwrap()
            .send(Message::Text(json.into()))
            .expect("Failed to send message");

        println!("Activity set successfully");
    } else {
        println!("Unexpected event: {}", json.evt);
    }

    let handle_app_change = move |notification: &mut NSNotification| unsafe {
        let socket = socket.clone();
        let user_info = &*notification.userInfo().expect("User info returned None");
        let object = &*user_info
            .objectForKey(NSWorkspaceApplicationKey)
            .expect("Error getting NSWorkspaceApplicationKey Value");
        let key_value: &NSRunningApplication = object
            .downcast_ref::<NSRunningApplication>()
            .expect("Value is not an NSRunningApplication");
        let localized_name = key_value
            .localizedName()
            .expect("Failed to capture application localizedName");
        println!("Application activated: {}", localized_name);

        let localized_name_to_str = format!("{}", localized_name);

        println!("Attempting to set activity: {}", localized_name_to_str);

        if localized_name_to_str != "Legcord" {
            let command = Command {
                cmd: "SET_ACTIVITY".to_string(),
                args: Args {
                    pid: 12345,
                    activity: Activity {
                        application_id: "1388287807533092985".to_string(),
                        details: format!("In {}", localized_name),
                        state: "Getting freaky with your mom".to_string(),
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

            socket
                .lock()
                .unwrap()
                .send(Message::Text(json.into()))
                .expect("Failed to send message");

            println!("Activity set successfully");
        }
    };

    FrontmostAppDetector::init(handle_app_change);

    unsafe {
        let current_run_loop = NSRunLoop::currentRunLoop();
        current_run_loop.run();
    }
}
