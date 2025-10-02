#[cfg(feature = "server")]
#[tokio::main]
async fn main() {
	leptos_panic::server::serve().await;
}
