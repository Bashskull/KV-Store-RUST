use tokio::net::TcpListener;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use crate::store::KvStore;

pub async fn run(store: KvStore) {
    // Bind to port 6380 on localhost
    // .await waits until the OS gives us the port
    let listener = TcpListener::bind("127.0.0.1:6380").await.unwrap();
    println!("Server listening on 127.0.0.1:6380");

    // Loop forever — accept one connection at a time
    loop {
        //         listener created
        //         ↓
        // loop:
        //     listener.accept()
        //         ↓
        //     someone connects
        //         ↓
        //     gives you (socket, addr)
        //         ↓
        //     you handle that client

        // .await pauses here until a client connects
        // (addr is the client's IP address — we don't use it but it's good to know it exists)
        //why unwrap? bcs if port is unavailable->crash. if available->just continue
        //returns socket and ip address

        let (socket, addr) = listener.accept().await.unwrap();
        println!("New connection from {}", addr);

        // Clone the store handle for this task
        // NOT copying data
        // Remember: this clones the Arc pointer, not the HashMap
        let store = store.clone();

        // Spawn a new async task to handle this client
        // The main loop immediately goes back to waiting for the next connection
        // This is how we handle many clients simultaneously
        tokio::spawn(async move {
            //the function neeche
            handle_connection(socket, store).await;
        });
        //main loop doesnt wait here, it goes back to accepting new client
    }
}

async fn handle_connection(socket: tokio::net::TcpStream, store: KvStore) {
    // Split socket into reader and writer
    let (reader, mut writer) = socket.into_split();

    // BufReader lets us read line by line
    let mut reader = BufReader::new(reader);
    let mut line = String::new();

    loop {
        line.clear();

        // Read one line from the client (.await = wait for data)
        // Returns number of bytes read — 0 means client disconnected
        let bytes_read = reader.read_line(&mut line).await.unwrap_or(0);
        if bytes_read == 0 {
            println!("Client disconnected");
            return;
        }

        // Parse and handle the command
        let response = handle_command(line.trim(), &store);

        // Send response back to client (with newline)
        writer
            .write_all(format!("{}\n", response).as_bytes())
            .await
            .unwrap_or(());
    }
}

fn handle_command(input: &str, store: &KvStore) -> String {
    // Split the input into parts by whitespace
    // "SET name Alice" → ["SET", "name", "Alice"]
    let parts: Vec<&str> = input.splitn(3, ' ').collect();

    if parts.is_empty() {
        return String::from("ERR empty command");
    }

    match parts[0].to_uppercase().as_str() {
        "SET" => {
            if parts.len() < 3 {
                return String::from("ERR usage: SET <key> <value>");
            }
            //set name alice
            store.set(parts[1].to_string(), parts[2].to_string());
            String::from("OK")
        }

        "GET" => {
            if parts.len() < 2 {
                return String::from("ERR usage: GET <key>");
            }
            match store.get(parts[1]) {
                Some(val) => val,
                None => String::from("NULL"),
            }
        }

        "DEL" => {
            if parts.len() < 2 {
                return String::from("ERR usage: DEL <key>");
            }
            match store.delete(parts[1]) {
                Some(_) => String::from("OK"),
                None => String::from("NULL"),
            }
        }

        _ => format!("ERR unknown command: {}", parts[0]),
    }
}