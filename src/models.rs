use std::fmt;

#[derive(Debug, Clone)]
pub struct Website {
    url: String,
}

#[derive(Debug)]
pub enum Status {
    ONLINE,
    OFFLINE,
}

#[derive(Debug)]
pub struct CheckerResult {
    url: String,
    status: Status,
    status_code: u32,
    response_time_ms: u128,
    error: Option<String>,
}

impl fmt::Display for Status {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Status::ONLINE => write!(f, "ONLINE"),
            Status::OFFLINE => write!(f, "OFFLINE"),
        }
    }
}
