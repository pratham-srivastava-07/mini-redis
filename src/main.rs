mod server;
mod client;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();

    if args.len() > 1 && args[1] == "client" {
        client::run_client().await?;
    } else {
        server::start_server().await?;
    }

    Ok(())
}