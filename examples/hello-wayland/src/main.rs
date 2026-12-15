//! `cosplay` adaptation of <https://github.com/emersion/hello-wayland>

use cosplay_agent::geometry::Dimensions;
use cosplay_protocols_wayland::{
    wl_pointer::{Button, ButtonState, WlPointerEvent},
    wl_shm::PixelFormat,
};
use cosplay_wayland_client::{compositor::CompositorHandle, seat::SeatHandle, shared_memory::ShmHandle};
use cosplay_xdg_shell_client::{ToplevelState, XdgWmBaseGlobal};

mod cat;
use cat::CatImage;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt::init();

    let (request_queue, event_mediator, mut registry_handle, sync_handle) = cosplay_client_core::ClientSetup::setup(None).await?;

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
    let mut shm_handle = registry_handle.bind::<ShmHandle>()?;
    // Sync roundtrip to ensure that the server has finished its announcement of
    // all supported pixel formats over `wl_shm::format` events.
    sync_handle.sync().await?;
    shm_handle.sync_supported_formats()?;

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
                // From <linux/input-event-codes.h>
                const BTN_LEFT: u32 = 0x110;

                if let WlPointerEvent::Button(Button { serial, button, state, .. }) = pointer_message?
                    && button == BTN_LEFT
                    && state.inner() == ButtonState::Pressed
                {
                    toplevel.interactive_move(&seat, serial)?;
                }
            }

            toplevel_message = toplevel.next_state() => {
                match toplevel_message? {
                    ToplevelState::ShouldClose => break,
                    ToplevelState::Configure { .. } => continue,
                }
            }
        }
    }

    Ok(())
}
