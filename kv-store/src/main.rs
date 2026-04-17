mod store;
mod server;

use store::KvStore;

#[tokio::main]
async fn main() {
    let store = KvStore::new();
    server::run(store).await;
}