mod commands;
mod db;
mod protocol;
mod server;

use clap::Parser;
use tracing::info;
use tracing_subscriber::fmt::format::FmtSpan;

#[derive(Parser, Debug)]
#[command(name = "redis2026")]
#[command(about = "A Redis-compatible in-memory key-value store", long_about = None)]
struct Args {
    #[arg(short, long, default_value = "6379")]
    port: u16,

    #[arg(short, long, default_value = "false")]
    verbose: bool,
}

#[tokio::main]
async fn main() {
    let args = Args::parse();

    // Initialize logging
    let log_level = if args.verbose {
        tracing::Level::TRACE
    } else {
        tracing::Level::INFO
    };

    tracing_subscriber::fmt()
        .with_max_level(log_level)
        .with_span_events(FmtSpan::CLOSE)
        .init();

    info!("Starting Redis2026 server on port {}", args.port);
    info!("Use redis-cli -p {} to connect", args.port);

    if let Err(e) = server::start_server(args.port).await {
        eprintln!("Server error: {}", e);
        std::process::exit(1);
    }
}
