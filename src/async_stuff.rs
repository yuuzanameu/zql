use log::Level;
use tokio::time;

async fn run() {
  log::info!("Sleeping");
  time::sleep(time::Duration::from_secs(1)).await;
  log::info!("Awake!")
}

async fn main() {
  run().await;
}
