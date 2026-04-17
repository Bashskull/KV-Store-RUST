# Concurrent KV Store — Rust, Tokio

An in-memory key-value store with TCP interface, concurrency, and persistence.
Built to learn Rust's ownership model, async runtime, and systems design patterns.

## Features
- `GET`, `SET`, `DEL` over TCP (text protocol)
- Concurrent clients via `tokio::spawn` async tasks
- Thread-safe shared state with `Arc<RwLock<HashMap>>`
- Write-Ahead Log (WAL) persistence — data survives restarts

## Architecture

```
Client (netcat/python)
    │  TCP :6380
    ▼
TcpListener (tokio)
    │  tokio::spawn per connection
    ▼
handle_connection()        ← one async task per client
    │  parses "SET key val"
    ▼
handle_command()
    │  calls store.set/get/delete
    ▼
KvStore
  Arc<RwLock<HashMap>>    ← shared across all tasks
  Arc<RwLock<File>>       ← WAL log, flushed on every write
```

## Running

```bash
cargo run
```

Connect with netcat:

```bash
nc 127.0.0.1 6380
SET name Alice
GET name        # → Alice
DEL name
GET name        # → NULL
```

## Running tests

```bash
cargo test
```

## Design decisions

**Why `RwLock` over `Mutex`?**
Reads are concurrent — many threads can GET simultaneously. `Mutex` would
serialize all operations including reads. `RwLock` only serializes writes.

**Why WAL over snapshotting?**
Append-only writes are faster than rewriting the full state. On restart,
replaying sequential log entries is simple and correct. The tradeoff is
unbounded log growth — production systems solve this with compaction.

**Why `Arc::clone()` per task instead of a global?**
Rust's ownership model prevents sharing references across thread boundaries
without `Arc`. Cloning the `Arc` is cheap — it increments a counter, not
the data. All tasks point to the same `HashMap`.# KV-Store-RUST
