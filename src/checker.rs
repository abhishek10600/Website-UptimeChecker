use reqwest::Client;
use std::time::Instant;

use crate::models::{CheckerResult, Status, Website};

pub async fn check_website(client: &Client, website: &Website) -> CheckerResult {
    let start_time = Instant::now();

    let response = client.get(&website.url).send().await;

    let response_time_ms = start_time.elapsed().as_millis();

    match response {
        Ok(response) => {
            let status_code = response.status();

            if status_code.is_success() {
                CheckerResult {
                    url: website.url.clone(),
                    status: Status::ONLINE,
                    status_code: Some(status_code.as_u16()),
                    response_time_ms,
                    error: None,
                }
            } else {
                CheckerResult {
                    url: website.url.clone(),
                    status: Status::OFFLINE,
                    status_code: Some(status_code.as_u16()),
                    response_time_ms,
                    error: Some(format!("HTTP {}", status_code)),
                }
            }
        }

        Err(err) => {
            let error_message = if err.is_timeout() {
                "Request timedout".to_string()
            } else {
                err.to_string()
            };

            CheckerResult {
                url: website.url.clone(),
                status: Status::OFFLINE,
                status_code: None,
                response_time_ms,
                error: Some(error_message),
            }
        }
    }
}
