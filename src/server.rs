use crate::commands::execute_command;
use crate::db::Database;
use crate::protocol::RespValue;
use bytes::{Buf, Bytes};
use std::sync::Arc;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tracing::{error, info};

pub async fn start_server(port: u16) -> Result<(), Box<dyn std::error::Error>> {
    let addr = format!("127.0.0.1:{}", port);
    let listener = TcpListener::bind(&addr).await?;
    info!("Redis2026 server listening on {}", addr);

    let db = Arc::new(Database::new());

    loop {
        let (socket, addr) = listener.accept().await?;
        info!("New connection from {}", addr);
        
        let db = db.clone();
        tokio::spawn(async move {
            if let Err(e) = handle_connection(socket, db).await {
                error!("Connection error: {}", e);
            }
        });
    }
}

async fn handle_connection(mut socket: TcpStream, db: Arc<Database>) -> Result<(), Box<dyn std::error::Error>> {
    let (mut reader, mut writer) = socket.split();
    let mut buffer = Vec::new();
    let mut reader = tokio::io::BufReader::new(&mut reader);

    loop {
        buffer.clear();
        
        // Read data from client
        let n = reader.read_buf(&mut buffer).await?;
        if n == 0 {
            break;
        }

        // Parse RESP command
        let data = buffer.clone();
        match RespValue::parse(&data) {
            Ok((cmd, _)) => {
                // Execute command
                let response = execute_command(&db, &cmd).await;
                
                // Send response
                let response_str = response.encode();
                writer.write_all(response_str.as_bytes()).await?;
                writer.flush().await?;
            }
            Err(e) => {
                let error = RespValue::Error(format!("Protocol error: {}", e));
                let response_str = error.encode();
                writer.write_all(response_str.as_bytes()).await?;
                writer.flush().await?;
            }
        }
    }

    Ok(())
}
