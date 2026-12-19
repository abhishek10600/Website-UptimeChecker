use std::fmt;

#[derive(Debug, Clone)]
pub struct Website {
    pub url: String,
}

#[derive(Debug)]
pub enum Status {
    ONLINE,
    OFFLINE,
}

#[derive(Debug)]
pub struct CheckerResult {
    pub url: String,
    pub status: Status,
    pub status_code: Option<u16>,
    pub response_time_ms: u128,
    pub error: Option<String>,
}

impl fmt::Display for Status {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Status::ONLINE => write!(f, "ONLINE"),
            Status::OFFLINE => write!(f, "OFFLINE"),
        }
    }
}
