# Redis2026 - A Redis Clone Built with Rust

> Learn Rust by building a distributed systems project

![Rust](https://img.shields.io/badge/Rust-1.76+-orange)
![License](https://img.shields.io/badge/License-MIT-blue)

## Overview

Redis2026 is a Redis-compatible in-memory key-value store built from scratch in Rust. This project is designed not just to be a working database, but also a **learning resource** to teach Rust fundamentals through practical application.

By building this project, you'll learn:
- Rust's ownership and borrowing system
- Async programming with Tokio
- TCP networking and protocol implementation
- Thread-safe data structures
- Error handling patterns

---

# Part 1: Rust Fundamentals

This section explains core Rust concepts used in the project with examples.

## 1. Ownership and Borrowing

Rust's unique memory management system that eliminates data races at compile time.

### Ownership Rules

```rust
// Each value in Rust has an owner
let s1 = String::from("hello");  // s1 owns the String
let s2 = s1;                      // ownership transferred to s2
// println!("{}", s1);           // ERROR: s1 no longer valid

// The borrow checker ensures memory safety
fn calculate_length(s: &String) -> usize {
    s.len()
} // s goes out of scope, but doesn't drop the String

let s1 = String::from("hello");
let len = calculate_length(&s1);  // borrow s1
println!("{} still owns '{}'", len, s1);  // s1 is still valid
```

### In This Project

```rust
// From db.rs - Using Arc for shared ownership
pub struct Database {
    data: Arc<RwLock<HashMap<String, DbValue>>>,
}

// Arc (Atomic Reference Counted) allows multiple parts of the
// program to own the same data without ownership transfer issues
let db = Arc::new(Database::new());
let db_clone = db.clone();  // increments reference count
```

## 2. Lifetimes

Lifetimes ensure references are valid for as long as they're used.

```rust
// Generic lifetime 'a ensures the returned reference lives as long as input
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}
```

### In This Project

```rust
// From db.rs - Lifetimes aren't needed here because we clone data
// but they're used internally in Tokio for async lifetimes
pub async fn get(&self, key: &str) -> Option<DbValue> {
    // &str is a string slice (reference), lifetime elided
    let data = self.data.read().await;
    data.get(key).cloned()
}
```

## 3. Traits

Traits define shared behavior, similar to interfaces in other languages.

```rust
// Define a trait
trait Summary {
    fn summarize(&self) -> String;
}

// Implement a trait
struct Article {
    title: String,
    author: String,
}

impl Summary for Article {
    fn summarize(&self) -> String {
        format!("{} by {}", self.title, self.author)
    }
}
```

### In This Project

```rust
// From db.rs - The Default trait
impl Default for Database {
    fn default() -> Self {
        Self::new()
    }
}

// Usage
let db = Database::default();  // same as Database::new()
```

## 4. Result and Error Handling

Rust uses `Result<T, E>` for fallible operations.

```rust
// Basic error handling
fn divide(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        Err(String::from("Division by zero"))
    } else {
        Ok(a / b)
    }
}

// Using match
match divide(10, 2) {
    Ok(result) => println!("Result: {}", result),
    Err(e) => println!("Error: {}", e),
}

// Using ? operator (propagates errors)
fn caller() -> Result<i32, String> {
    let result = divide(10, 0)?;  // returns early if error
    Ok(result)
}
```

### In This Project

```rust
// From protocol.rs - Proper error handling
fn parse_integer(cursor: &mut Cursor<&[u8]>) -> Result<(RespValue, usize), String> {
    let line = read_line(cursor)?;
    let n = line.parse::<i64>()
        .map_err(|e: std::num::ParseIntError| e.to_string())?;
    Ok((RespValue::Integer(n), cursor.position() as usize))
}

// From main.rs - Using ?
fn main() -> Result<(), Box<dyn std::error::Error>> {
    server::start_server(args.port).await?;
    Ok(())
}
```

## 5. Async/Await with Tokio

Async programming allows non-blocking operations.

```rust
// Async function
async fn fetch_data() -> String {
    // This doesn't block the thread
    tokio::time::sleep(std::time::Duration::from_secs(1)).await;
    "data".to_string()
}

// Running async
#[tokio::main]
async fn main() {
    let result = fetch_data().await;
    println!("{}", result);
}
```

### In This Project

```rust
// From server.rs - Async TCP server
pub async fn start_server(port: u16) -> Result<(), Box<dyn std::error::Error>> {
    let addr = format!("127.0.0.1:{}", port);
    let listener = TcpListener::bind(&addr).await?;  // async bind
    
    loop {
        let (socket, addr) = listener.accept().await?;  // async accept
        // Spawn new task for each connection
        tokio::spawn(async move {
            handle_connection(socket, db).await;
        });
    }
}
```

## 6. Concurrency: Mutex and RwLock

Thread-safe data access primitives.

```rust
// Mutex - exclusive access
use std::sync::Mutex;

let counter = Mutex::new(0);
{
    let mut num = counter.lock().unwrap();
    *num += 1;
} // lock automatically released

// RwLock - multiple readers or single writer
use std::sync::RwLock;

let data = RwLock::new(vec![1, 2, 3]);

// Read - multiple allowed
{
    let reader = data.read().unwrap();
    println!("{:?}", *reader);
}

// Write - exclusive
{
    let mut writer = data.write().unwrap();
    writer.push(4);
}
```

### In This Project

```rust
// From db.rs - RwLock for thread-safe database
pub struct Database {
    data: Arc<RwLock<HashMap<String, DbValue>>>,
    expires: Arc<RwLock<HashMap<String, Instant>>>,
}

impl Database {
    pub async fn set(&self, key: String, value: DbValue, ttl_ms: Option<u64>) {
        // Write lock - exclusive access
        let mut data = self.data.write().await;
        data.insert(key.clone(), value);
        
        if let Some(ms) = ttl_ms {
            let mut expires = self.expires.write().await;
            expires.insert(key, Instant::now() + Duration::from_millis(ms));
        }
    }

    pub async fn get(&self, key: &str) -> Option<DbValue> {
        // Read lock - multiple readers allowed
        let data = self.data.read().await;
        data.get(key).cloned()
    }
}
```

## 7. Enums and Pattern Matching

Powerful type system for modeling states.

```rust
// Enum with data
enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(i32, i32, i32),
}

// Pattern matching
fn process_message(msg: Message) {
    match msg {
        Message::Quit => println!("Quit"),
        Message::Move { x, y } => println!("Move to ({}, {})", x, y),
        Message::Write(text) => println!("Write: {}", text),
        Message::ChangeColor(r, g, b) => println!("RGB: {}, {}, {}", r, g, b),
    }
}

// Using if let for single case
let msg = Message::Write(String::from("hello"));
if let Message::Write(text) = msg {
    println!("Got text: {}", text);
}
```

### In This Project

```rust
// From protocol.rs - RESP protocol values
#[derive(Debug, Clone, PartialEq)]
pub enum RespValue {
    SimpleString(String),
    Error(String),
    Integer(i64),
    BulkString(Option<String>),
    Array(Vec<RespValue>),
    Null,
}

// Pattern matching in command execution
let command = match &args[0] {
    RespValue::BulkString(Some(s)) | RespValue::SimpleString(s) => s.to_uppercase(),
    _ => return RespValue::Error("ERR invalid command".to_string()),
};

match command.as_str() {
    "PING" => execute_ping(args).await,
    "SET" => execute_set(db, args).await,
    "GET" => execute_get(db, args).await,
    _ => RespValue::Error(format!("ERR unknown command '{}'", command)),
}

// From db.rs - Storing different value types
pub enum DbValue {
    String(String),
    Integer(i64),
    List(Vec<String>),
    Set(Vec<String>),
    Hash(HashMap<String, String>),
}
```

## 8. Generics

Write flexible, type-safe code.

```rust
// Generic function
fn largest<T: std::cmp::PartialOrd>(list: &[T]) -> &T {
    let mut largest = &list[0];
    for item in list {
        if item > largest {
            largest = item;
        }
    }
    largest
}

// Generic struct
struct Point<T> {
    x: T,
    y: T,
}

impl<T> Point<T> {
    fn new(x: T, y: T) -> Self {
        Self { x, y }
    }
}
```

### In This Project

```rust
// From server.rs - Generic error handling
async fn handle_connection(
    socket: TcpStream, 
    db: Arc<Database>
) -> Result<(), Box<dyn std::error::Error>> {
    // Box<dyn Error> is a trait object that can hold any error type
}
```

## 9. Module System

Organize code into reusable units.

```rust
// File: src/lib.rs or main.rs
mod module_name;           // load mod.rs or module_name.rs

pub mod inner {
    pub fn public_function() {}
    fn private_function() {}
}

// Use modules
use crate::inner::public_function;
use super::parent_module;  // relative to parent
```

### In This Project

```rust
// From main.rs - Module declarations
mod commands;
mod db;
mod protocol;
mod server;

// Using modules
use crate::db::Database;
use crate::protocol::RespValue;
use crate::commands::execute_command;
```

## 10. Smart Pointers

```rust
// Box<T> - heap allocation
let boxed = Box::new(5);
println!("{}", boxed);  // automatically dereferenced

// Rc<T> - reference counting (single-threaded)
use std::rc::Rc;
let data = Rc::new(vec![1, 2, 3]);
let clone1 = Rc::clone(&data);
let clone2 = Rc::clone(&data);
// Dropped when all Rc's are dropped

// Arc<T> - atomic reference counting (multi-threaded)
use std::sync::Arc;
let data = Arc::new(Database::new());
let handle = std::thread::spawn(move || {
    // data can be safely used here
});
```

### In This Project

```rust
// From server.rs - Arc for shared database across tasks
let db = Arc::new(Database::new());

loop {
    let (socket, _) = listener.accept().await?;
    let db = db.clone();  // clone for each connection
    tokio::spawn(async move {
        handle_connection(socket, db).await;
    });
}
```

---

# Part 2: Project Architecture

## How It Works

```
┌─────────────────────────────────────────────────────────────┐
│                    Client (redis-cli/nc)                    │
│                  *1\r\n$4\r\nPING\r\n                      │
└────────────────────────────┬────────────────────────────────┘
                             │ TCP Connection
                             ▼
┌─────────────────────────────────────────────────────────────┐
│                    server.rs                                 │
│  - TcpListener binds to port                                │
│  - Accepts connections                                       │
│  - Spawns task per connection                                │
└────────────────────────────┬────────────────────────────────┘
                             │ Raw bytes
                             ▼
┌─────────────────────────────────────────────────────────────┐
│                   protocol.rs                                │
│  - RESP Parser (Redis Serialization Protocol)                │
│  - Converts: *1\r\n$4\r\nPING\r\n → RespValue::Array      │
└────────────────────────────┬────────────────────────────────┘
                             │ Parsed command
                             ▼
┌─────────────────────────────────────────────────────────────┐
│                  commands.rs                                │
│  - Command dispatcher                                       │
│  - Routes to appropriate handler                            │
└────────────────────────────┬────────────────────────────────┘
                             │ Command
                             ▼
┌─────────────────────────────────────────────────────────────┐
│                     db.rs                                    │
│  - In-memory HashMap                                        │
│  - RwLock for thread safety                                 │
│  - TTL management                                          │
└────────────────────────────┬────────────────────────────────┘
                             │ Response
                             ▼
┌─────────────────────────────────────────────────────────────┐
│                   protocol.rs                                │
│  - RESP Encoder                                             │
│  - Converts: RespValue → +PONG\r\n                          │
└────────────────────────────┬────────────────────────────────┘
                             │ Encoded response
                             ▼
                     Back to Client
```

## Redis Serialization Protocol (RESP)

Redis uses a simple text-based protocol:

```
# Simple String
+OK\r\n

# Error
-ERR message\r\n

# Integer
:1000\r\n

# Bulk String
$6\r\nfoobar\r\n

# Array
*2\r\n$3\r\nfoo\r\n$3\r\nbar\r\n

# Null
$-1\r\n
```

### Example: SET foo bar

Client sends:
```
*3\r\n$3\r\nSET\r\n$3\r\nfoo\r\n$3\r\nbar\r\n
```

Parsed as Array of 3 bulk strings: ["SET", "foo", "bar"]

---

# Part 3: Building and Running

## Prerequisites

- Rust 1.76+ (Install: https://rustup.rs/)

```bash
# Verify installation
rustc --version
cargo --version
```

## Build

```bash
cd redis2026
cargo build --release
```

## Run

```bash
# Default port (6379)
./target/release/redis2026

# Custom port
./target/release/redis2026 --port 6380

# Verbose logging
./target/release/redis2026 --verbose
```

## Test

### Using netcat

```bash
# PING
echo -e '*1\r\n$4\r\nPING\r\n' | nc localhost 6379
# Response: +PONG

# SET
echo -e '*3\r\n$3\r\nSET\r\n$3\r\nfoo\r\n$3\r\nbar\r\n' | nc localhost 6379
# Response: +OK

# GET
echo -e '*2\r\n$3\r\nGET\r\n$3\r\nfoo\r\n' | nc localhost 6379
# Response: $3\r\nbar

# INCR
echo -e '*2\r\n$4\r\nINCR\r\n$7\r\ncounter\r\n' | nc localhost 6379
# Response: :1

# KEYS
echo -e '*2\r\n$4\r\nKEYS\r\n$1\r\n*\r\n' | nc localhost 6379
# Response: *2\r\n$7\r\ncounter\r\n$3\r\nfoo
```

### Using redis-cli (if installed)

```bash
redis-cli -p 6379 PING
redis-cli -p 6379 SET mykey "hello"
redis-cli -p 6379 GET mykey
redis-cli -p 6379 INCR counter
redis-cli -p 6379 KEYS "*"
redis-cli -p 6379 EXPIRE mykey 10
redis-cli -p 6379 TTL mykey
```

---

# Part 4: Supported Commands

| Command | Description | Example |
|---------|-------------|---------|
| PING | Test connection | `PING` |
| ECHO | Echo message | `ECHO "hello"` |
| SET | Set key-value | `SET key value` |
| SET key PX ms | Set with TTL | `SET key value PX 5000` |
| GET | Get value | `GET key` |
| DEL | Delete keys | `DEL key1 key2` |
| EXISTS | Check existence | `EXISTS key` |
| INCR | Atomic increment | `INCR counter` |
| DECR | Atomic decrement | `DECR counter` |
| EXPIRE | Set expiration | `EXPIRE key 10` |
| TTL | Time to live | `TTL key` |
| KEYS | Pattern search | `KEYS *` |
| TYPE | Value type | `TYPE key` |

---

# Part 5: Learning Path

## Suggested Order

1. **Start Here**: Read `main.rs` to understand the entry point
2. **Networking**: Study `server.rs` for async TCP handling
3. **Protocol**: Read `protocol.rs` to understand RESP
4. **Commands**: Examine `commands.rs` for dispatching
5. **Data**: Study `db.rs` for concurrent data structures

## Exercises to Extend

1. **Add Hash support**: Extend DbValue and commands
2. **Persistence**: Implement SAVE to disk (RDB format)
3. **Pub/Sub**: Add publish/subscribe functionality
4. **Replication**: Implement master-replica sync

---

# Project Structure

```
redis2026/
├── Cargo.toml           # Dependencies
├── README.md            # This file
└── src/
    ├── main.rs        # Entry point + CLI parsing
    ├── server.rs     # TCP server + connection handling
    ├── protocol.rs   # RESP parser/serializer
    ├── commands.rs   # Command execution
    └── db.rs         # In-memory database
```

---

# Why This Project?

## What You Learn

1. **Systems Programming**: Deep understanding of memory and concurrency
2. **Networking**: TCP sockets, protocols, async I/O
3. **Data Structures**: HashMap implementation, TTL management
4. **Error Handling**: Proper Result types throughout
5. **Project Organization**: Modular Rust code structure

## Interview Value

This project demonstrates:
- Deep understanding of how databases work
- Low-level systems programming skills
- Ability to implement network protocols
- Concurrency and thread safety knowledge

---

# References

- [The Rust Book](https://doc.rust-lang.org/book/) - Official Rust tutorial
- [Tokio Docs](https://tokio.rs/) - Async runtime
- [Redis Protocol Spec](https://redis.io/docs/reference/protocol-spec/) - RESP specification
- [Build Your Own Redis](https://build-your-own.redis.dev/) - Similar project

---

# License

MIT
