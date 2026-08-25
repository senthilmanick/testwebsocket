from websockets.sync.server import serve

HOST = "127.0.0.1"
PORT = 8080

def handler(websocket):
    for message in websocket:
        print(f"received: {message}")
        websocket.send(f"Hello {message} from Python Sync Server")

def main():
    with serve(handler, HOST, PORT) as server:
        print(f"Python WebSocket Sync Server: ws://{HOST}:{PORT}")
        server.serve_forever()

if __name__ == "__main__":
    main()