# Python vs Rust WebSocket Comparison

This example runs both backends at the same time.

- Python WebSocket server: `ws://127.0.0.1:8080`
- Rust WebSocket server: `ws://127.0.0.1:8081`
- Frontend: `http://127.0.0.1:8000`

The browser sends the same text to both backends and displays the responses and
browser-measured round-trip latency side by side.

## 1. Start the Python backend

Python dependencies are managed with `uv`.

```bash
cd python_backend
uv sync
uv run python server.py
```

## 2. Start the Rust backend

In a second terminal:

```bash
cd rust_backend
cargo run
```

## 3. Start the frontend

In a third terminal:

```bash
cd frontend
python3 -m http.server 8000
```

Then open:

    http://127.0.0.1:8000

Enter a name or message and click:

    Send to Both

You should see something like:

    Python
    Hello Curious from Python
    Round trip: 1.234 ms

    Rust
    Hello Curious from Rust
    Round trip: 0.842 ms

Note: a single round-trip measurement is not a meaningful benchmark. This is
only a minimal side-by-side comparison showing that the same JavaScript client
can talk to both implementations.
