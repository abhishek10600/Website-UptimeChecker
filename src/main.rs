mod app;

mod models;

use tokio::time::{Duration, sleep};

#[tokio::main]
async fn main() {
    println!("Initializing Pulsecheck...");

    app::initialize().await;

    println!("Pulsecheck started");

    sleep(Duration::from_secs(10)).await;

    println!("Pulsecheck closed");
}
