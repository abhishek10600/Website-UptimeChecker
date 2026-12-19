use tokio::time::{Duration, sleep};

pub async fn initialize() {
    println!("Initializing app");

    load_configuration().await;

    connect_services().await;

    println!("Application initialization completed");
}

async fn load_configuration() {
    println!("Loading configuration...");

    sleep(Duration::from_secs(2)).await;

    println!("Configuration loaded successfully!");
}

async fn connect_services() {
    println!("Connecting services...");

    sleep(Duration::from_secs(5)).await;

    println!("Services connected successfully!");
}
