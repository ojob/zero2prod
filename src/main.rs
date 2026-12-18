use zero2prod::run;

#[tokio::main]
async fn main() -> Result<(), std::io::Error> {
    let addr = "127.0.0.1";
    let port = "8041";
    run(addr, port)?.await?;
    Ok(())
}
