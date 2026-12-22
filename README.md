# Rust Website Uptime Checker

A lightweight asynchronous website uptime checker built with **Rust, Tokio, and Reqwest**.

This CLI application checks whether a website is online or offline by sending an HTTP GET request and measuring its response time. It also captures the HTTP status code and reports errors such as request timeouts and connection failures.

## Features

- **Website Availability:** Checks whether a website is online or offline.
- **Asynchronous HTTP Requests:** Uses Tokio for asynchronous execution.
- **HTTP Client:** Uses Reqwest to send HTTP GET requests.
- **Response Time Measurement:** Measures how long a website takes to respond.
- **HTTP Status Codes:** Captures and displays the HTTP response status code.
- **Request Timeout:** Sets a maximum request timeout of 5 seconds.
- **Error Handling:** Handles request failures and timeout errors.
- **Modular Architecture:** Separates application logic, data models, and website-checking functionality.

## Tech Stack

| Technology | Purpose |
|---|---|
| Rust | Programming language |
| Tokio | Asynchronous runtime |
| Reqwest | HTTP client |
| std::time::Instant | Response time measurement |

## Project Structure

```text
uptime_checker/
│
├── src/
│   ├── main.rs
│   ├── app.rs
│   ├── models.rs
│   └── checker.rs
│
├── Cargo.toml
└── README.md
```

### Module Responsibilities

**main.rs**
- Entry point of the application.
- Initializes the Tokio runtime.
- Creates the HTTP client.
- Reads the website URL from command-line arguments.
- Calls the website checker.
- Displays the results.

**models.rs**
- Defines the `Website` struct.
- Defines the `Status` enum.
- Defines the `CheckerResult` struct.
- Implements `Display` for the website status.

**checker.rs**
- Contains the website-checking logic.
- Sends HTTP GET requests.
- Measures response time.
- Determines whether the website is online or offline.
- Handles HTTP errors and request timeouts.

## Getting Started

### Prerequisites

Make sure you have Rust and Cargo installed.

Check your installation:

```bash
rustc --version
cargo --version
```

### Installation

Clone the repository:

```bash
git clone https://github.com/abhishek10600/Website-UptimeChecker.git
```

Navigate into the project directory:

```bash
cd uptime_checker
```

Install dependencies and build the project:

```bash
cargo build
```

## Usage

Run the application using Cargo and provide a website URL as a command-line argument.

```bash
cargo run -- https://google.com
```

You can also check other websites:

```bash
cargo run -- https://github.com
```

```bash
cargo run -- https://www.rust-lang.org
```

## Example Output

For a website that is online:

```text
Website: https://google.com
Status: ONLINE
HTTP Status Code: Some(200)
Response Time in Ms: 142
```

For a website that returns an unsuccessful HTTP status:

```text
Website: https://example.com
Status: OFFLINE
HTTP Status Code: Some(404)
Response Time in Ms: 120
Error: HTTP 404 Not Found
```

For a request timeout:

```text
Website: https://example.com
Status: OFFLINE
HTTP Status Code: None
Response Time in Ms: 5000
Error: Request timedout
```

*Note: Response times and HTTP status codes are illustrative and will vary depending on the website and network conditions.*

## How It Works

The application follows a simple execution flow:

1. The user provides a website URL through the command line.
2. The application creates an HTTP client with a 5-second timeout.
3. The website URL is passed to the `check_website()` function.
4. An asynchronous HTTP GET request is sent using Reqwest.
5. `Instant` measures the time taken by the request.
6. The HTTP response is evaluated:
   - HTTP 2xx: Website is considered online.
   - Other HTTP status codes: Website is considered offline.
   - Request errors: Website is considered offline.
7. The result is returned as a `CheckerResult` struct.
8. The application prints the website's status, HTTP status code, response time, and any errors.

## Future Improvements

Potential improvements for future versions:

- [ ] Monitor multiple websites simultaneously.
- [ ] Continuously monitor websites at configurable intervals.
- [ ] Introduce concurrent health checks using Tokio tasks.
- [ ] Add command-line argument parsing with Clap.
- [ ] Export monitoring results to JSON or CSV.
- [ ] Store historical uptime data.
- [ ] Calculate uptime percentages.
- [ ] Add structured logging.
- [ ] Build a dashboard to visualize website availability.

## Learning Objectives

This project is designed to practice and understand:

- Rust structs and enums.
- Ownership and borrowing.
- Traits and trait implementations.
- Modules and code organization.
- Error handling with `Result` and `Option`.
- Asynchronous programming with `async` and `await`.
- Tokio runtime.
- HTTP requests with Reqwest.
- Measuring execution time.
- Working with external crates.

## License

This project is open-source and available for learning and experimentation.
