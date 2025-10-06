use kvstore::key_value_client::KeyValueClient;
use kvstore::{SetRequest, GetRequest, DeleteRequest};
use std::io::{self, Write};

pub mod kvstore {
    tonic::include_proto!("kvstore");
}

pub async fn run_client() -> Result<(), Box<dyn std::error::Error>> {
    let mut client = KeyValueClient::connect("http://[::1]:50051").await?;

    println!("Connected to gRPC Key-Value Store!");
    println!("Commands: set <key> <value>, get <key>, delete <key>, exit");

    loop {
        print!("> ");
        io::stdout().flush().unwrap(); // flush to show prompt immediately

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        let parts: Vec<&str> = input.trim().split_whitespace().collect();

        if parts.is_empty() {
            continue;
        }

        let command = parts[0].to_lowercase();

        match command.as_str() {
            "set" => {
                if parts.len() < 3 {
                    println!("Usage: set <key> <value>");
                    continue;
                }
                let key = parts[1].to_string();
                let value = parts[2..].join(" "); // allows spaces in values

                let response = client
                    .set(SetRequest { key, value })
                    .await?
                    .into_inner();

                println!("{}", response.message);
            }

            "get" => {
                if parts.len() != 2 {
                    println!("Usage: get <key>");
                    continue;
                }
                let key = parts[1].to_string();

                let response = client
                    .get(GetRequest { key })
                    .await?
                    .into_inner();

                if response.found {
                    println!("Value: {}", response.value);
                } else {
                    println!("{}", response.message);
                }
            }

            "delete" => {
                if parts.len() != 2 {
                    println!("Usage: delete <key>");
                    continue;
                }
                let key = parts[1].to_string();

                let response = client
                    .delete(DeleteRequest { key })
                    .await?
                    .into_inner();

                if response.success {
                    println!("{}", response.message);
                } else {
                    println!("{}", response.message);
                }
            }

            "exit" | "quit" => {
                println!("Goodbye");
                break;
            }

            _ => println!("Unknown command: {}", command),
        }
    }

    Ok(())
}
