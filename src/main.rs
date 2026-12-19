mod app;

mod models;

mod checker;

use reqwest::Client;
use std::env;
use std::{error::Error, time::Duration};
use tokio;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let client = Client::builder().timeout(Duration::from_secs(5)).build()?;

    let user_arg: Vec<String> = env::args().collect();

    let website_url = &user_arg[1];

    let website = models::Website {
        url: website_url.to_string(),
    };

    let result = checker::check_website(&client, &website).await;

    println!("Website: {}", result.url);
    println!("Status: {}", result.status);
    println!("HTTP Status Code: {:?}", result.status_code);
    println!("Response Time in Ms: {}", result.response_time_ms);

    if let Some(error) = &result.error {
        println!("Error: {}", error);
    }

    Ok(())
}
