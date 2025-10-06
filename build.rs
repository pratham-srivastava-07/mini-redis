// compiling .proto file in rust

fn main() -> Result<(), Box<dyn std::error::Error>> {
    tonic_build::configure()
    .build_server(true)
    .compile(&["proto/kvstore.proto"], &["proto"])?;

    Ok(())
}
