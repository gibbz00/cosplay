//! `cosplay` adaptation of <https://github.com/emersion/hello-wayland>

use std::{borrow::Cow, ffi::CStr};

use cosplay_client_core::{RegistryHandle, SyncHandle};
use cosplay_client_linux_dmabuf::LinuxDmaBuf;
use cosplay_client_wayland::compositor::CompositorHandle;
use cosplay_client_xdg_shell::XdgWmBaseGlobal;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt::init();

    let _vk = VulkanHandle::new()?;

    let (mut registry_handle, _sync_handle) = setup_cosplay().await?;

    let linux_dmabuf = registry_handle.bind::<LinuxDmaBuf>()?;

    // Prepare surface.
    let compositor_handle = registry_handle.bind::<CompositorHandle>()?;

    let (wm_base_handle, ping_pong_task) = registry_handle.bind::<XdgWmBaseGlobal>()?.into_parts();
    tokio::spawn(ping_pong_task.run());

    let toplevel = wm_base_handle.create_toplevel(&compositor_handle).await?;
    toplevel.set_title("hello-vulkan")?;

    let mut feedback_handle = linux_dmabuf.get_surface_feedback(toplevel.as_ref())?;
    let _feedback = feedback_handle.get_all().await?;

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
    debug_instance: ash::ext::debug_utils::Instance,
    debug_callback: ash::vk::DebugUtilsMessengerEXT,
}

impl VulkanHandle {
    fn new() -> Result<Self, Box<dyn std::error::Error>> {
        // SAFETY: Assuming "libvulkan.so" points to the vulkan loader.
        let entry = unsafe { ash::Entry::load() }?;

        let app_info = ash::vk::ApplicationInfo::default()
            .application_name(c"hello-vulkan")
            .application_version(ash::vk::make_api_version(0, 0, 1, 0))
            .api_version(ash::vk::API_VERSION_1_2);

        // Otherwise `create_debug_utils_messenger()` will
        // just cause the program to crash ¯_(ツ)_/¯
        let extensions = [ash::ext::debug_utils::NAME.as_ptr()];

        let create_info = ash::vk::InstanceCreateInfo::default()
            .application_info(&app_info)
            // .enabled_layer_names(&layers)
            .enabled_extension_names(&extensions);

        // XXX: Unclear which invariants need be held.
        let instance = unsafe { entry.create_instance(&create_info, None) }?;

        let (debug_instance, debug_callback) = Self::init_logger(&entry, &instance)?;

        Ok(VulkanHandle { entry, instance, debug_instance, debug_callback })
    }

    fn init_logger(
        entry: &ash::Entry,
        instance: &ash::Instance,
    ) -> Result<(ash::ext::debug_utils::Instance, ash::vk::DebugUtilsMessengerEXT), ash::vk::Result> {
        use ash::vk::{DebugUtilsMessageSeverityFlagsEXT, DebugUtilsMessageTypeFlagsEXT};

        let debug_info = ash::vk::DebugUtilsMessengerCreateInfoEXT::default()
            .message_severity(
                DebugUtilsMessageSeverityFlagsEXT::ERROR
                    | DebugUtilsMessageSeverityFlagsEXT::WARNING
                    | DebugUtilsMessageSeverityFlagsEXT::INFO,
            )
            .message_type(
                DebugUtilsMessageTypeFlagsEXT::GENERAL
                    | DebugUtilsMessageTypeFlagsEXT::VALIDATION
                    | DebugUtilsMessageTypeFlagsEXT::PERFORMANCE,
            )
            .pfn_user_callback(Some(vulkan_debug_callback));

        let debug_instance = ash::ext::debug_utils::Instance::new(entry, instance);

        // SAFETY: Instance not concurrently in use, and the extension has been loaded.
        let debug_callback = unsafe { debug_instance.create_debug_utils_messenger(&debug_info, None) }?;

        return Ok((debug_instance, debug_callback));

        unsafe extern "system" fn vulkan_debug_callback(
            message_severity: DebugUtilsMessageSeverityFlagsEXT,
            message_type: DebugUtilsMessageTypeFlagsEXT,
            p_callback_data: *const ash::vk::DebugUtilsMessengerCallbackDataEXT<'_>,
            _user_data: *mut std::os::raw::c_void,
        ) -> ash::vk::Bool32 {
            fn ptr_to_ctr(message: *const i8) -> Cow<'static, str> {
                match message.is_null() {
                    true => Default::default(),
                    false => unsafe { CStr::from_ptr(message).to_string_lossy() },
                }
            }

            let callback_data = unsafe { *p_callback_data };
            let message_id_number = callback_data.message_id_number;

            let message_id_name = ptr_to_ctr(callback_data.p_message_id_name);
            let message = ptr_to_ctr(callback_data.p_message);

            let message_type = match message_type {
                DebugUtilsMessageTypeFlagsEXT::GENERAL => "general",
                DebugUtilsMessageTypeFlagsEXT::VALIDATION => "validation",
                DebugUtilsMessageTypeFlagsEXT::PERFORMANCE => "performance",
                _ => "",
            };

            match message_severity {
                DebugUtilsMessageSeverityFlagsEXT::VERBOSE => tracing::debug!(%message_id_name, message_id_number, message_type, %message),
                DebugUtilsMessageSeverityFlagsEXT::INFO => tracing::info!(%message_id_name, message_id_number, message_type, %message),
                DebugUtilsMessageSeverityFlagsEXT::WARNING => tracing::warn!(%message_id_name, message_id_number, message_type, %message),
                DebugUtilsMessageSeverityFlagsEXT::ERROR => tracing::error!(%message_id_name, message_id_number, message_type, %message),
                // Rather this over unreachable!.
                _ => tracing::trace!(%message_id_name, message_id_number, message_type, %message),
            }

            ash::vk::FALSE
        }
    }
}

impl Drop for VulkanHandle {
    fn drop(&mut self) {
        // SAFETY: Instance concurrently in use.
        unsafe { self.debug_instance.destroy_debug_utils_messenger(self.debug_callback, None) };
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
