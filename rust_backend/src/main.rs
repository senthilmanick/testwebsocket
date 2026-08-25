use futures_util::{SinkExt, StreamExt};
use tokio::net::{TcpListener, TcpStream};
use tokio_tungstenite::accept_async;
use tokio_tungstenite::tungstenite::Message;

const HOST: &str = "127.0.0.1";
const PORT: u16 = 8081;

async fn handle_connection(stream: TcpStream) {
    let mut websocket = match accept_async(stream).await {
        Ok(ws) => ws,
        Err(e) => {
            eprintln!("WebSocket handshake error: {e}");
            return;
        }
    };

    println!("Rust client connected");

    while let Some(message) = websocket.next().await {
        match message {
            Ok(Message::Text(text)) => {
                println!("Rust received: {text}");

                let reply = format!("Hello {text} from Rust");

                if let Err(e) = websocket.send(Message::Text(reply.into())).await {
                    eprintln!("send error: {e}");
                    break;
                }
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

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let address = format!("{HOST}:{PORT}");
    let listener = TcpListener::bind(&address).await?;

    println!("Rust WebSocket server: ws://{address}");

    loop {
        let (stream, _) = listener.accept().await?;
        tokio::spawn(handle_connection(stream));
    }
}
