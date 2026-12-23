//! `cosplay` adaptation of <https://github.com/emersion/hello-wayland>

use cosplay_client_core::ScopedObjectHandle;
use cosplay_client_wayland::compositor::CompositorHandle;
use cosplay_client_xdg_shell::{ToplevelState, XdgWmBaseGlobal};
use cosplay_protocols_linux_dmabuf::zwp_linux_dmabuf_v1::ZwpLinuxDmabufV1;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt::init();

    setup_vulkan()?;

    Ok(())
}

fn setup_vulkan() -> Result<(), Box<dyn std::error::Error>> {
    // SAFETY: Assuming "libvulkan.so" points to the vulkan loader.
    let entry = unsafe { ash::Entry::load() }?;

    // XXX: Unclear which invariants need be held.
    let instance = unsafe {
        entry.create_instance(
            &ash::vk::InstanceCreateInfo::default().application_info(
                &ash::vk::ApplicationInfo::default()
                    .application_name(c"hello-vulkan")
                    .application_version(ash::vk::make_api_version(0, 0, 1, 0))
                    .api_version(ash::vk::API_VERSION_1_2),
            ),
            None,
        )
    }?;

    // FIXME: instance needs bo be manually dropped.

    Ok(())
}

async fn setup_cosplay() -> Result<(), Box<dyn std::error::Error>> {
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
    toplevel.set_title("hello-vulkan")?;

    // Prepare buffer.
    let linux_dmabuf = registry_handle.bind_raw::<ZwpLinuxDmabufV1>().map(ScopedObjectHandle::from)?;

    let buffer = todo!();

    let (toplevel, committed_buffer) = toplevel.attach(Some(buffer))?.commit()?;

    loop {
        if let Some(ToplevelState::ShouldClose) = toplevel.try_next_state().await? {
            break;
        }
    }

    Ok(())
}
