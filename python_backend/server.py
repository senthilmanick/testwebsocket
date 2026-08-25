import asyncio
import websockets


HOST = "127.0.0.1"
PORT = 8080


async def handler(websocket):
    print("Python client connected")

    try:
        async for message in websocket:
            print(f"Python received: {message}")
            await websocket.send(f"Hello {message} from Python")

    except websockets.ConnectionClosed:
        print("Python client disconnected")


async def main():
    async with websockets.serve(handler, HOST, PORT):
        print(f"Python WebSocket server: ws://{HOST}:{PORT}")
        await asyncio.Future()


if __name__ == "__main__":
    asyncio.run(main())
