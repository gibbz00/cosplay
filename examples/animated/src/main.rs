//! `cosplay` adaptation of <https://github.com/emersion/hello-wayland>

use cosplay_agent::geometry::{Dimensions, Rectangle};
use cosplay_core_client::{RegistryHandle, SyncHandle};
use cosplay_protocols_wayland::wl_shm::PixelFormat;
use cosplay_wayland_client::{
    compositor::{CompositorHandle, Empty},
    shared_memory::{Available, ShmBuffer, ShmHandle},
};
use cosplay_xdg_shell_client::{TopLevelState, ToplevelHandle, XdgWmBaseGlobal};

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

    let (request_queue, event_mediator, mut registry_handle, sync_handle) = cosplay_core_client::ClientSetup::setup(None).await?;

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
    let shm_handle = create_shm_handle(&mut registry_handle, &sync_handle).await?;
    // Initial width and height arbitrary. Compositor sends preferred size in
    // xdg_topelevel.configure event after first "draw".
    let dimensions = Dimensions { width: 128, height: 128 };
    let buffer_a = shm_handle.create_shm_buffer(dimensions, PIXEL_FORMAT)?;
    let buffer_b = shm_handle.create_shm_buffer(dimensions, PIXEL_FORMAT)?;

    animate(toplevel, buffer_a, buffer_b).await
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

async fn animate(
    mut surface: ToplevelHandle<Empty>,
    mut front_buffer: ShmBuffer<Available>,
    mut back_buffer: ShmBuffer<Available>,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut timestamp = 0;

    fill(&mut front_buffer, timestamp_to_period(timestamp));

    loop {
        let callback_frame = surface.as_ref().callback_frame()?;

        let Dimensions { width, height } = front_buffer.dimensions();
        let pending_surface = surface.attach(Some(front_buffer))?;

        // FIXME: check if required on resize
        // Indicate that we want to overwrite everything.
        pending_surface.as_ref().damage_buffer(Rectangle { x: 0, y: 0, width, height })?;

        let (empty_surface, committed_buffer) = pending_surface.commit()?;

        surface = empty_surface;

        // Prepare the next buffer whilst the current is being drawn.
        if let Some(config) = surface.try_next_state().await? {
            match config {
                TopLevelState::ShouldClose => break,
                TopLevelState::Configure { serial, change } => {
                    // TODO: assert that next buffer is large enough
                }
            }
        }

        fill(&mut back_buffer, timestamp_to_period(timestamp));
        front_buffer = back_buffer;

        // Expecting this to be about the roundtrip duration commit request + compositor memcopy +
        // release event. Local testing showed a value of about 1ms. Which is well below the limit
        // of ~16ms for 60 FPS.
        back_buffer = committed_buffer.expect("Surface attached with null buffer.").release().await?;

        // Wait for when the callback suggests that we should commit a new frame.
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

fn fill(buffer: &mut ShmBuffer<Available>, period: u8) {
    use palette::IntoColor;

    let color: palette::Srgb = palette::Hsv::new_srgb(period, 190, 190).into_format().into_color();
    let (r, g, b) = color.into_components();
    let pixel_data = [lossy(b), lossy(g), lossy(r), 0xFF];

    for chunk in buffer.as_mut_slice().as_chunks_mut::<PIXEL_DENSITY>().0 {
        *chunk = pixel_data;
    }

    const fn lossy(unit: f32) -> u8 {
        (unit * 255.0) as u8
    }
}
