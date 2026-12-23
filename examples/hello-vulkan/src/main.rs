//! `cosplay` adaptation of <https://github.com/emersion/hello-wayland>

use cosplay_client_core::{RegistryHandle, SyncHandle};
use cosplay_client_linux_dmabuf::LinuxDmaBuf;
use cosplay_client_wayland::compositor::CompositorHandle;
use cosplay_client_xdg_shell::XdgWmBaseGlobal;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt::init();

    // let vk = VulkanHandle::new()?;

    let (mut registry_handle, _sync_handle) = setup_cosplay().await?;

    let linux_dmabuf = registry_handle.bind::<LinuxDmaBuf>()?;

    // Prepare surface.
    let compositor_handle = registry_handle.bind::<CompositorHandle>()?;

    let (wm_base_handle, ping_pong_task) = registry_handle.bind::<XdgWmBaseGlobal>()?.into_parts();
    tokio::spawn(ping_pong_task.run());

    let toplevel = wm_base_handle.create_toplevel(&compositor_handle).await?;
    toplevel.set_title("hello-vulkan")?;

    let mut feedback_handle = linux_dmabuf.get_surface_feedback(toplevel.as_ref())?;
    let feedback = feedback_handle.get_all().await?;

    // let (toplevel, committed_buffer) = toplevel.attach(Some(buffer))?.commit()?;

    // loop {
    //     if let Some(ToplevelState::ShouldClose) = toplevel.try_next_state().await? {
    //         break;
    //     }
    // }

    Ok(())
}

struct VulkanHandle {
    entry: ash::Entry,
    instance: ash::Instance,
}

impl VulkanHandle {
    fn new() -> Result<Self, Box<dyn std::error::Error>> {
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

        Ok(VulkanHandle { entry, instance })
    }
}

impl Drop for VulkanHandle {
    fn drop(&mut self) {
        // XXX: Unclear which invariants need be held.
        // SAFETY: Entry still being held.
        unsafe { self.instance.destroy_instance(None) };
    }
}

async fn setup_cosplay() -> Result<(RegistryHandle, SyncHandle), Box<dyn std::error::Error>> {
    let (request_queue, event_mediator, registry_handle, sync_handle) = cosplay_client_core::setup(None).await?;

    tokio::spawn(request_queue.run());
    tokio::spawn(event_mediator.run());

    // Sync roundtrip to ensure that all globals have been advertised.
    sync_handle.sync().await?;

    Ok((registry_handle, sync_handle))
}
