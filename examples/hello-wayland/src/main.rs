//! `cosplay` adaptation of <https://github.com/emersion/hello-wayland>

use cosplay_agent::geometry::Dimensions;
use cosplay_core_client::{RegistryHandle, RequestError, SyncHandle};
use cosplay_protocols_wayland::{
    wl_pointer::{Button, ButtonState, WlPointerEvent},
    wl_shm::PixelFormat,
};
use cosplay_wayland_client::{
    compositor::{CompositorHandle, Empty},
    seat::SeatHandle,
    shared_memory::ShmHandle,
};
use cosplay_xdg_shell_client::{TopLevelState, ToplevelHandle, XdgWmBaseGlobal};

mod cat;
use cat::CatImage;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt::init();

    let (request_queue, event_mediator, mut registry_handle, sync_handle) = cosplay_core_client::ClientSetup::setup(None).await?;

    tokio::spawn(request_queue.run());
    tokio::spawn(event_mediator.run());

    // Sync roundtrip to ensure that all globals have been advertised.
    sync_handle.sync().await?;

    // Prepare surface.
    let wl_compositor_handle = registry_handle.bind::<CompositorHandle>()?;

    let (wm_base_handle, ping_pong_task) = registry_handle.bind::<XdgWmBaseGlobal>()?.into_parts();
    tokio::spawn(ping_pong_task.run());

    let toplevel = wm_base_handle.create_toplevel(&wl_compositor_handle).await?;
    toplevel.set_title("hello-wayland")?;

    // Prepare buffer.
    let shm_handle = create_shm_handle(&mut registry_handle, &sync_handle).await?;
    let mut buffer = shm_handle.create_shm_buffer(
        Dimensions { width: CatImage::WIDTH, height: CatImage::HEIGHT },
        PixelFormat::Argb8888,
    )?;
    buffer.write(CatImage::BYTES);

    // Display buffer. Dropping the assigned variables causes the corresponding
    // object destructors to be sent.
    let (mut toplevel, _committed_buffer) = toplevel.attach(Some(buffer))?.commit()?;

    let mut seat = registry_handle.bind::<SeatHandle>()?;

    // Sync roundtrip to ensure seat capability exchange has finished.
    sync_handle.sync().await?;

    let mut pointer = seat.get_pointer()?;

    loop {
        tokio::select! {
            pointer_message = pointer.next_event() => {
                let event = pointer_message?;
                handle_pointer_event(event, &seat, &toplevel)?;
            }

            toplevel_message = toplevel.next_state() => {
                match toplevel_message? {
                    TopLevelState::ShouldClose => break,
                    TopLevelState::Configure { .. } => continue,
                }
            }
        }
    }

    Ok(())
}

async fn create_shm_handle(
    registry_handle: &mut RegistryHandle,
    sync_handle: &SyncHandle,
) -> Result<ShmHandle, Box<dyn std::error::Error>> {
    let mut shm_handle = registry_handle.bind::<ShmHandle>()?;

    // Sync roundtrip to ensure that the server has finished its announcement of
    // all supported pixel formats over `wl_shm::format` events.
    sync_handle.sync().await?;

    shm_handle.sync_supported_formats()?;

    Ok(shm_handle)
}

fn handle_pointer_event(event: WlPointerEvent, seat: &SeatHandle, top_level: &ToplevelHandle<Empty>) -> Result<(), RequestError> {
    // From <linux/input-event-codes.h>
    const BTN_LEFT: u32 = 0x110;

    if let WlPointerEvent::Button(Button { serial, button, state, .. }) = event
        && button == BTN_LEFT
        && state.inner() == ButtonState::Pressed
    {
        top_level.interactive_move(seat, serial)?;
    }

    Ok(())
}
