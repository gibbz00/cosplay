//! `cosplay` adaptation of <https://github.com/emersion/hello-wayland>

use cosplay_agent::geometry::{Dimensions, Rectangle};
use cosplay_client_wayland::{
    buffer::{Available, Buffer, BufferResize},
    compositor::{CompositorHandle, Empty},
    shared_memory::{ShmBuffer, ShmHandle},
};
use cosplay_client_xdg_shell::{ToplevelHandle, ToplevelState, XdgWmBaseGlobal};
use cosplay_protocols_wayland::wl_shm::PixelFormat;

const PIXEL_FORMAT: PixelFormat = PixelFormat::Argb8888;
const PIXEL_DENSITY: usize = const {
    match cosplay_agent::pixel_format::bytes_per_pixel(PIXEL_FORMAT) {
        Some(density) => density as usize,
        None => unreachable!(),
    }
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt::init();

    let (request_queue, event_mediator, mut registry_handle, sync_handle) = cosplay_client_core::setup(None).await?;

    tokio::spawn(request_queue.run());
    tokio::spawn(event_mediator.run());

    // Sync roundtrip to ensure that all globals have been advertised.
    sync_handle.sync().await?;

    // Prepare surface.
    let compositor_handle = registry_handle.bind::<CompositorHandle>()?;

    let (wm_base_handle, ping_pong_task) = registry_handle.bind::<XdgWmBaseGlobal>()?.into_parts();
    tokio::spawn(ping_pong_task.run());

    let toplevel = wm_base_handle.create_toplevel(&compositor_handle).await?;
    toplevel.set_title("animated")?;

    // Prepare buffer.
    let mut shm_handle = registry_handle.bind::<ShmHandle>()?;
    // Sync roundtrip to ensure that the server has finished its announcement of
    // all supported pixel formats over `wl_shm::format` events.
    sync_handle.sync().await?;
    shm_handle.sync_supported_formats()?;

    // Initial width and height are arbitrary. Compositor sends preferred size
    // in xdg_topelevel.configure event after first "draw".
    let buffer = shm_handle.create_shm_buffer(Dimensions { width: 128, height: 128 }, PIXEL_FORMAT)?;

    animate(toplevel, buffer).await
}

async fn animate(mut surface: ToplevelHandle<Empty>, mut buffer: Buffer<Available, ShmBuffer>) -> Result<(), Box<dyn std::error::Error>> {
    let mut timestamp = 0;

    loop {
        let callback_frame = surface.as_ref().callback_frame()?;

        fill(&mut buffer, timestamp_to_period(timestamp));

        let Dimensions { width, height } = buffer.memory().current_size().dimensions();

        let pending_surface = surface.attach(Some(buffer))?;

        // Indicate that we want to overwrite everything.
        // TODO: Check if damage is required on resize.
        pending_surface.as_ref().damage_buffer(Rectangle { x: 0, y: 0, width, height })?;

        let (empty_surface, committed_buffer) = pending_surface.commit()?;
        surface = empty_surface;

        // Expecting this to be about the roundtrip duration commit request + compositor memcopy +
        // release event. Local testing showed a value of about 1ms. Which is well below the limit
        // of ~16ms for 60 FPS.
        buffer = committed_buffer.expect("Surface attached with null buffer.").release().await?;

        if let Some(state_change) = surface.try_next_state().await? {
            match state_change {
                ToplevelState::ShouldClose => break,
                ToplevelState::Configure { serial, change } => {
                    if let Some(size_hint) = change.size_hint {
                        buffer = buffer.resize(size_hint)?;
                        surface.ack_configure(serial)?;
                    }
                }
            }
        }

        // Wait for when the compositor suggests that we should commit a new frame.
        timestamp = callback_frame.await?;
    }

    Ok(())
}

fn timestamp_to_period(timestamp: u32) -> u8 {
    const PERIOD_MS: u32 = 4000;

    // [0, PERIOD_MS]
    let millisecond = timestamp % PERIOD_MS;
    // [0, 255]
    ((millisecond * 255) / PERIOD_MS) as u8
}

fn fill(buffer: &mut Buffer<Available, ShmBuffer>, period: u8) {
    use palette::IntoColor;

    let color: palette::Srgb = palette::Hsv::new_srgb(period, 190, 190).into_format().into_color();
    let (r, g, b) = color.into_components();
    let pixel_data = [lossy(b), lossy(g), lossy(r), 0xFF];

    for chunk in buffer.memory_mut().as_mut_slice().as_chunks_mut::<PIXEL_DENSITY>().0 {
        *chunk = pixel_data;
    }

    const fn lossy(unit: f32) -> u8 {
        (unit * 255.0) as u8
    }
}
