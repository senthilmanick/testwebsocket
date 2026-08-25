use std::net::TcpListener;
use tungstenite::{accept, Message};

const HOST: &str = "127.0.0.1";
const PORT: u16 = 8081;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let address = format!("{HOST}:{PORT}");
    let listener = TcpListener::bind(&address)?;

    println!("Rust WebSocket Sync Server: ws://{address}");

    for stream in listener.incoming() {
        let stream = stream?;
        println!("Rust client connected");

        let mut websocket = match accept(stream) {
            Ok(ws) => ws,
            Err(e) => {
                eprintln!("WebSocket handshake error: {e}");
                continue;
            }
        };

        loop {
            match websocket.read() {
                Ok(Message::Text(text)) => {
                    println!("Rust received: {text}");
                    let reply = format!("Hello {text} from Rust Sync Server");
                    websocket.send(Message::Text(reply.into()))?;
                }
                Ok(Message::Close(_)) => {
                    println!("Rust client disconnected");
                    break;
                }
                Ok(_) => {}
                Err(e) => {
                    eprintln!("WebSocket error: {e}");
                    break;
                }
            }
        }
    }

    Ok(())
}