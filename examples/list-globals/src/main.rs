//! List all compositor globals.

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let (request_queue, event_mediator, mut registry_handle, sync_handle) = cosplay_client_core::setup(None).await?;

    tokio::spawn(request_queue.run());
    tokio::spawn(event_mediator.run());

    // Sync roundtrip to ensure that all globals have been advertised.
    sync_handle.sync().await?;

    for global in registry_handle.globals()? {
        println!("{global:?}");
    }

    Ok(())
}
