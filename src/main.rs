use frontmost::{app::FrontmostApp, start_nsrunloop, Detector};
mod discord;
use discord::DiscordClient;

#[derive(Debug)]
struct App {
    discord: DiscordClient,
    frontmost: String,
}

impl App {
    fn new(url: &str) -> Self {
        App {
            discord: DiscordClient::new(url),
            frontmost: String::new(),
        }
    }
}

impl FrontmostApp for App {
    fn set_frontmost(&mut self, new_value: &str) {
        self.frontmost = new_value.to_string();
    }
    fn update(&mut self) {
        println!("Application activated: {}", self.frontmost);

        if self.frontmost != "Legcord" {
            self.discord.set_activity(&self.frontmost);
        }
    }
}

fn main() {
    let my_app = App::new("ws://127.0.0.1:6463");

    Detector::init(Box::new(my_app));

    start_nsrunloop!();
}
