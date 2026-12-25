// TEMP:
#![allow(missing_docs)]

use std::{
    borrow::Cow,
    collections::HashSet,
    ffi::CStr,
    os::fd::{FromRawFd, OwnedFd},
    sync::Arc,
};

use ash::vk::ImageAspectFlags;
use cosplay_agent::geometry::Rectangle;
use cosplay_client_linux_dmabuf::{LinuxDmaBuf, params::AddParams};
use cosplay_client_wayland::compositor::CompositorHandle;
use cosplay_client_xdg_shell::{ToplevelState, XdgWmBaseGlobal};
use cosplay_protocols_linux_dmabuf::zwp_linux_buffer_params_v1::Flags;

const VK_FORMAT: ash::vk::Format = ash::vk::Format::R8G8B8A8_UNORM;
const DRM_FORMAT: drm_fourcc::DrmFourcc = drm_fourcc::DrmFourcc::Argb8888;

const RENDER_WIDTH: u32 = 800;
const RENDER_HEIGHT: u32 = 600;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt::init();

    let (request_queue, event_mediator, mut registry_handle, sync_handle) = cosplay_client_core::setup(None).await?;

    tokio::spawn(request_queue.run());
    tokio::spawn(event_mediator.run());

    // Sync roundtrip to ensure that all globals have been advertised.
    sync_handle.sync().await?;

    let linux_dmabuf = registry_handle.bind::<LinuxDmaBuf>()?;

    // Prepare surface.
    let compositor_handle = registry_handle.bind::<CompositorHandle>()?;

    let (wm_base_handle, ping_pong_task) = registry_handle.bind::<XdgWmBaseGlobal>()?.into_parts();
    tokio::spawn(ping_pong_task.run());

    let mut toplevel = wm_base_handle.create_toplevel(&compositor_handle).await?;
    toplevel.set_title("hello-vulkan")?;

    let mut feedback_handle = linux_dmabuf.get_surface_feedback(toplevel.as_ref())?;
    let feedback = feedback_handle.get_all().await?;

    // NOTE: main_device is deprecated for new interface versions.
    //
    // Proper usage should check if main device is set first, and the iterate
    // over the tranches if not.
    let main_tranche = feedback.main_device().expect("No main device provided");

    // Proper usage should provide a list where next device selected from the
    // feedback if first was not found.
    let vk = VulkanHandle::new(main_tranche.device)?;

    // Find modifiers supported by wayland.
    let wayland_modifiers = main_tranche
        .format
        .iter()
        .copied()
        .filter_map(|(format, modifier)| (format == DRM_FORMAT as u32).then_some(modifier))
        .collect::<HashSet<_>>();

    // Find modifiers supported by Vulkan, (and remove some we know we don't want).
    let vk_modifiers = vk.filter_vulkan_modifiers();

    // Intersection of modifiers supported by wayland, vulkan, and the example.
    let intersecting_modifiers = vk_modifiers
        .into_iter()
        .filter(|modifier| wayland_modifiers.contains(modifier))
        .collect::<Vec<_>>();

    let vk_image = vk.init_image(&intersecting_modifiers)?;

    let mut buffer = linux_dmabuf
        .create_params()?
        .add_plane(AddParams {
            fd: vk_image.drm_fd.clone(),
            offset: vk_image.offset as u32,
            stride: vk_image.stride as u32,
            modifier: vk_image.selected_modifier,
        })?
        .finish(cosplay_client_linux_dmabuf::params::CreateParams {
            width: RENDER_WIDTH,
            height: RENDER_HEIGHT,
            format: DRM_FORMAT as u32,
            flags: Flags::empty(),
        })
        .await?;

    vk.record_command_buffer()?;

    loop {
        // XXX: Assuming this blocks the entire thread, need to think how
        // this integrated with async stuff. Suppore explicit drm sync would solve this?
        unsafe { vk.logical_device.wait_for_fences(&[vk_image.fence], true, 0) }?;

        unsafe { vk.logical_device.reset_fences(&[vk_image.fence]) }?;

        {
            let command_buffers = [vk.command_buffer];
            let submit_info = ash::vk::SubmitInfo::default().command_buffers(&command_buffers);
            unsafe { vk.logical_device.queue_submit(vk.device_queue, &[submit_info], vk_image.fence) }?;
        }

        let pending_surface = toplevel.attach(Some(buffer))?;

        pending_surface
            .as_ref()
            .damage_buffer(Rectangle { x: 0, y: 0, width: RENDER_WIDTH as u16, height: RENDER_HEIGHT as u16 })?;

        let (empty_toplevel, committed_buffer) = pending_surface.commit()?;
        toplevel = empty_toplevel;

        let mut release_future = Box::pin(committed_buffer.expect("Surface attached with null buffer.").release());

        loop {
            tokio::select! {
                buffer_result = (&mut release_future) => {
                    buffer = buffer_result?;
                    break;
                },
                toplevel_result = toplevel.try_next_state() => {
                    if let Some(ToplevelState::ShouldClose) = toplevel_result? {
                        return Ok(());
                    }
                }
            };
        }
    }
}

struct VulkanImageHandle<'d> {
    image: ash::vk::Image,
    image_view: ash::vk::ImageView,
    device_memory: ash::vk::DeviceMemory,

    fence: ash::vk::Fence,

    selected_modifier: u64,
    offset: u64,
    stride: u64,
    drm_fd: Arc<OwnedFd>,

    logical_device: &'d ash::Device,
}

impl Drop for VulkanImageHandle<'_> {
    fn drop(&mut self) {
        let VulkanImageHandle { image, device_memory, .. } = self;

        // SAFETY: Memory belongs to device, and no longer in use.
        unsafe { self.logical_device.free_memory(*device_memory, None) };

        // SAFETY: Image belongs to device.
        unsafe { self.logical_device.destroy_image(*image, None) };
    }
}

struct VulkanHandle {
    entry: ash::Entry,
    instance: ash::Instance,

    physical_device: ash::vk::PhysicalDevice,
    logical_device: ash::Device,

    shader_module: ash::vk::ShaderModule,
    pipeline_layout: ash::vk::PipelineLayout,
    compute_pipeline: ash::vk::Pipeline,

    device_queue: ash::vk::Queue,
    command_pool: ash::vk::CommandPool,
    command_buffer: ash::vk::CommandBuffer,

    debug_instance: ash::ext::debug_utils::Instance,
    debug_callback: ash::vk::DebugUtilsMessengerEXT,

    descriptor_pool: ash::vk::DescriptorPool,
    descriptor_set_layout: ash::vk::DescriptorSetLayout,
    descriptor_set: ash::vk::DescriptorSet,
}

impl VulkanHandle {
    const DESCRIPTOR_TYPE: ash::vk::DescriptorType = ash::vk::DescriptorType::STORAGE_IMAGE;

    pub fn init_image(&self, selected_modifiers: &[u64]) -> Result<VulkanImageHandle<'_>, Box<dyn std::error::Error>> {
        let image_handle = self.create_image(selected_modifiers)?;

        let image_info = [ash::vk::DescriptorImageInfo::default()
            .image_view(image_handle.image_view)
            .image_layout(ash::vk::ImageLayout::GENERAL)];

        let write_descriptor = ash::vk::WriteDescriptorSet::default()
            .dst_set(self.descriptor_set)
            .descriptor_count(1)
            .descriptor_type(Self::DESCRIPTOR_TYPE)
            .image_info(&image_info);

        unsafe {
            self.logical_device.update_descriptor_sets(&[write_descriptor], &[]);
        }

        Ok(image_handle)
    }

    fn create_image(&self, selected_modifiers: &[u64]) -> Result<VulkanImageHandle<'_>, Box<dyn std::error::Error>> {
        const EXTERNAL_MEMORY_TYPE_FLAGS: ash::vk::ExternalMemoryHandleTypeFlags = ash::vk::ExternalMemoryHandleTypeFlags::DMA_BUF_EXT;

        let drm_mods = ash::vk::ImageDrmFormatModifierListCreateInfoEXT::default().drm_format_modifiers(selected_modifiers);
        let mut ext_image_create_info = ash::vk::ExternalMemoryImageCreateInfo::default().handle_types(EXTERNAL_MEMORY_TYPE_FLAGS);
        ext_image_create_info.p_next = (&raw const drm_mods).cast();

        let img_create_info = ash::vk::ImageCreateInfo::default()
            .push_next(&mut ext_image_create_info)
            // 2D type but 3d extent??
            .image_type(ash::vk::ImageType::TYPE_2D)
            .format(VK_FORMAT)
            .extent(ash::vk::Extent3D { width: RENDER_WIDTH, height: RENDER_HEIGHT, depth: 1 })
            .mip_levels(1)
            .array_layers(1)
            .samples(ash::vk::SampleCountFlags::TYPE_1)
            .tiling(ash::vk::ImageTiling::DRM_FORMAT_MODIFIER_EXT)
            .usage(ash::vk::ImageUsageFlags::STORAGE);

        // SAFETY: Device points to an actual handle and has been created with at least one queue.
        let image = unsafe { self.logical_device.create_image(&img_create_info, None) }?;

        // SAFETY: Physical device points to a proper handle.
        let physical_device_memory_properties = unsafe { self.instance.get_physical_device_memory_properties(self.physical_device) };

        // SAFETY: Image and device handles valid, and image created from the corresponding device.
        let image_memory_info = unsafe { self.logical_device.get_image_memory_requirements(image) };

        let memory_type_index = physical_device_memory_properties
            .memory_types_as_slice()
            .iter()
            .enumerate()
            .find_map(|(memory_type_index, memory_type)| {
                let memory_type_supported = image_memory_info.memory_type_bits & (1 << memory_type_index) == 1;

                let memory_type_local = memory_type.property_flags.contains(ash::vk::MemoryPropertyFlags::DEVICE_LOCAL);

                (memory_type_supported && memory_type_local).then_some(memory_type_index as u32)
            })
            .ok_or("No suitable memory type found.")?;

        let dedicated_alloc_info = ash::vk::MemoryDedicatedAllocateInfo::default().image(image);
        let mut export_alloc_info = ash::vk::ExportMemoryAllocateInfo::default().handle_types(EXTERNAL_MEMORY_TYPE_FLAGS);
        export_alloc_info.p_next = (&raw const dedicated_alloc_info).cast();
        let alloc_info = ash::vk::MemoryAllocateInfo::default()
            .memory_type_index(memory_type_index)
            .allocation_size(image_memory_info.size)
            .push_next(&mut export_alloc_info);

        let device_memory = unsafe { self.logical_device.allocate_memory(&alloc_info, None) }?;

        // SAFETY: See vkBindImageMemory "Valid Usage" doc section.
        unsafe { self.logical_device.bind_image_memory(image, device_memory, 0) }?;

        // TODO: Can this be done directly after image creation?
        let selected_modifier = {
            let mut props = ash::vk::ImageDrmFormatModifierPropertiesEXT::default();
            let drm_device = ash::ext::image_drm_format_modifier::Device::new(&self.instance, &self.logical_device);
            unsafe { drm_device.get_image_drm_format_modifier_properties(image, &mut props) }?;
            props.drm_format_modifier
        };

        let image_layout = {
            let subresource = ash::vk::ImageSubresource::default().aspect_mask(ImageAspectFlags::MEMORY_PLANE_0_EXT);
            unsafe { self.logical_device.get_image_subresource_layout(image, subresource) }
        };

        let drm_fd = {
            let fd_device = ash::khr::external_memory_fd::Device::new(&self.instance, &self.logical_device);

            let info = ash::vk::MemoryGetFdInfoKHR::default()
                .memory(device_memory)
                .handle_type(EXTERNAL_MEMORY_TYPE_FLAGS);

            let fd = unsafe { fd_device.get_memory_fd(&info) }.map(|raw_fd| unsafe { OwnedFd::from_raw_fd(raw_fd) })?;

            Arc::new(fd)
        };

        let image_view = {
            let subresource = ash::vk::ImageSubresourceRange::default()
                .aspect_mask(ash::vk::ImageAspectFlags::COLOR)
                .layer_count(1)
                .level_count(1);

            let create_info = ash::vk::ImageViewCreateInfo::default()
                .image(image)
                // Why can't these be inferred from create_image params?
                .view_type(ash::vk::ImageViewType::TYPE_2D)
                .format(VK_FORMAT)
                .subresource_range(subresource);

            unsafe { self.logical_device.create_image_view(&create_info, None) }?
        };

        let fence = {
            let create_info = ash::vk::FenceCreateInfo::default().flags(ash::vk::FenceCreateFlags::SIGNALED);
            unsafe { self.logical_device.create_fence(&create_info, None) }?
        };

        Ok(VulkanImageHandle {
            image,
            image_view,
            device_memory,
            fence,
            selected_modifier,
            offset: image_layout.offset,
            stride: image_layout.row_pitch,
            drm_fd,
            logical_device: &self.logical_device,
        })
    }

    fn record_command_buffer(&self) -> ash::prelude::VkResult<()> {
        const BINDPOINT: ash::vk::PipelineBindPoint = ash::vk::PipelineBindPoint::COMPUTE;

        unsafe { self.logical_device.device_wait_idle() }?;

        unsafe {
            self.logical_device
                .reset_command_pool(self.command_pool, ash::vk::CommandPoolResetFlags::default())
        }?;

        let begin_info = ash::vk::CommandBufferBeginInfo::default();

        unsafe { self.logical_device.begin_command_buffer(self.command_buffer, &begin_info) }?;

        unsafe {
            self.logical_device
                .cmd_bind_pipeline(self.command_buffer, BINDPOINT, self.compute_pipeline)
        };

        unsafe {
            self.logical_device.cmd_bind_descriptor_sets(
                self.command_buffer,
                BINDPOINT,
                self.pipeline_layout,
                0,
                &[self.descriptor_set],
                &[],
            )
        };

        unsafe {
            self.logical_device
                .cmd_dispatch(self.command_buffer, RENDER_WIDTH.div_ceil(16), RENDER_HEIGHT.div_ceil(16), 1)
        };

        unsafe { self.logical_device.end_command_buffer(self.command_buffer) }?;

        Ok(())
    }

    fn new(wayland_device: u64) -> Result<Self, Box<dyn std::error::Error>> {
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

        let physical_device = Self::find_physical_device(&instance, wayland_device)?.ok_or("Main device not enumerated by Vulkan.")?;

        let (logical_device, queue_family_index) = Self::create_logical_device(&instance, physical_device)?;

        let device_queue = unsafe { logical_device.get_device_queue(queue_family_index, 0) };

        let command_pool = {
            let create_info = ash::vk::CommandPoolCreateInfo::default().queue_family_index(queue_family_index);
            unsafe { logical_device.create_command_pool(&create_info, None) }?
        };

        let command_buffer = {
            let alloc_info = ash::vk::CommandBufferAllocateInfo::default()
                .command_pool(command_pool)
                .level(ash::vk::CommandBufferLevel::PRIMARY)
                .command_buffer_count(1);

            let vec = unsafe { logical_device.allocate_command_buffers(&alloc_info) }?;

            vec[0]
        };

        let descriptor_pool = {
            let pool_sizes = [ash::vk::DescriptorPoolSize::default().descriptor_count(1)];

            let create_info = ash::vk::DescriptorPoolCreateInfo::default().pool_sizes(&pool_sizes).max_sets(1);

            unsafe { logical_device.create_descriptor_pool(&create_info, None) }?
        };

        let descriptor_set_layout = {
            let bindings = [ash::vk::DescriptorSetLayoutBinding::default()
                .descriptor_type(Self::DESCRIPTOR_TYPE)
                .descriptor_count(1)
                .stage_flags(ash::vk::ShaderStageFlags::COMPUTE)];

            let create_info = ash::vk::DescriptorSetLayoutCreateInfo::default().bindings(&bindings);

            unsafe { logical_device.create_descriptor_set_layout(&create_info, None) }?
        };

        let descriptor_set = {
            let layouts = [descriptor_set_layout];

            let alloc_info = ash::vk::DescriptorSetAllocateInfo::default()
                .set_layouts(&layouts)
                .descriptor_pool(descriptor_pool);

            let vec = unsafe { logical_device.allocate_descriptor_sets(&alloc_info) }?;

            vec[0]
        };

        let shader_module = {
            let shader_code = include_bytes!(concat!(env!("OUT_DIR"), "/clear.spv"));

            let create_info = ash::vk::ShaderModuleCreateInfo {
                code_size: shader_code.len(),
                p_code: shader_code.as_ptr().cast(),
                ..Default::default()
            };

            unsafe { logical_device.create_shader_module(&create_info, None) }?
        };

        let pipeline_layout = {
            let layouts = &[descriptor_set_layout];

            let create_info = ash::vk::PipelineLayoutCreateInfo::default().set_layouts(layouts);

            unsafe { logical_device.create_pipeline_layout(&create_info, None) }?
        };

        let compute_pipeline = {
            let stage_info = ash::vk::PipelineShaderStageCreateInfo::default()
                .stage(ash::vk::ShaderStageFlags::COMPUTE)
                .module(shader_module)
                .name(c"main");

            let create_info = ash::vk::ComputePipelineCreateInfo::default()
                .layout(pipeline_layout)
                .stage(stage_info)
                .base_pipeline_index(-1);

            let vec = unsafe { logical_device.create_compute_pipelines(ash::vk::PipelineCache::null(), &[create_info], None) }
                .map_err(|(_pipelines, err)| err)?;

            vec[0]
        };

        Ok(VulkanHandle {
            entry,
            instance,
            physical_device,
            logical_device,

            shader_module,
            pipeline_layout,
            compute_pipeline,

            device_queue,
            command_buffer,
            command_pool,

            debug_instance,
            debug_callback,

            descriptor_pool,
            descriptor_set_layout,
            descriptor_set,
        })
    }

    fn filter_vulkan_modifiers(&self) -> Vec<u64> {
        const MAX_PROPS: usize = 64;
        let mut mod_props = [ash::vk::DrmFormatModifierPropertiesEXT::default(); MAX_PROPS];
        let mut mod_list = ash::vk::DrmFormatModifierPropertiesListEXT::default().drm_format_modifier_properties(&mut mod_props);
        let mut fmt_props = ash::vk::FormatProperties2::default().push_next(&mut mod_list);
        // SAFETY: Physical device points to a valid handle.
        unsafe {
            self.instance
                .get_physical_device_format_properties2(self.physical_device, VK_FORMAT, &mut fmt_props)
        };

        let modifier_count = mod_list.drm_format_modifier_count as usize;

        mod_props[..modifier_count]
            .iter()
            .filter_map(|format_properties| {
                // Skip implicit modifier usage.
                let explicit = format_properties.drm_format_modifier != drm_fourcc::DrmModifier::Invalid.into();

                // Let's skip formats which require more than one plane,
                // ex. I915_FORMAT_MOD_Y_TILED_CCS.
                let single_plane = format_properties.drm_format_modifier_plane_count == 1;

                // Minimum requirement is to store the image output.
                let store_image = format_properties
                    .drm_format_modifier_tiling_features
                    .contains(ash::vk::FormatFeatureFlags::STORAGE_IMAGE);

                (explicit && single_plane && store_image).then_some(format_properties.drm_format_modifier)
            })
            .collect()
    }

    fn find_physical_device(instance: &ash::Instance, wayland_device: u64) -> ash::prelude::VkResult<Option<ash::vk::PhysicalDevice>> {
        let wayland_minor = rustix::fs::minor(wayland_device);
        let wayland_major = rustix::fs::major(wayland_device);

        // XXX: Unclear which invariants need be held.
        let pdevices = unsafe { instance.enumerate_physical_devices() }?;

        for pdevice in pdevices {
            let mut drm_props = ash::vk::PhysicalDeviceDrmPropertiesEXT::default();
            let mut props = ash::vk::PhysicalDeviceProperties2::default().push_next(&mut drm_props);
            // XXX: Unclear which invariants need be held.
            unsafe { instance.get_physical_device_properties2(pdevice, &mut props) };

            if drm_props.has_primary == ash::vk::TRUE {
                let vk_major = drm_props.primary_major as u32;
                let vk_minor = drm_props.primary_minor as u32;

                if wayland_major == vk_major && wayland_minor == vk_minor {
                    return Ok(Some(pdevice));
                }
            }

            if drm_props.has_render == ash::vk::TRUE {
                let vk_major = drm_props.render_major as u32;
                let vk_minor = drm_props.render_minor as u32;

                if wayland_major == vk_major && wayland_minor == vk_minor {
                    return Ok(Some(pdevice));
                }
            }
        }

        Ok(None)
    }

    fn create_logical_device(
        instance: &ash::Instance,
        physical_device: ash::vk::PhysicalDevice,
    ) -> Result<(ash::Device, u32), Box<dyn std::error::Error>> {
        // XXX: filter by wayland drm format + modifier
        let mut props = ash::vk::PhysicalDeviceProperties2::default();
        unsafe { instance.get_physical_device_properties2(physical_device, &mut props) };

        // Find first queue on device supporting compute.
        // XXX: Unclear which invariants need be held.
        let queue_family_index = unsafe { instance.get_physical_device_queue_family_properties(physical_device) }
            .iter()
            .enumerate()
            // FIXME: should this not be GRPAPHICS flag?
            .find_map(|(index, info)| info.queue_flags.contains(ash::vk::QueueFlags::COMPUTE).then_some(index as u32))
            .ok_or("No queue found.")?;

        // One queue for now.
        let queue_info = [ash::vk::DeviceQueueCreateInfo::default()
            .queue_family_index(queue_family_index)
            .queue_priorities(&[1.0])];

        let extensions = [
            ash::khr::external_memory_fd::NAME.as_ptr(),
            ash::ext::external_memory_dma_buf::NAME.as_ptr(),
            ash::ext::image_drm_format_modifier::NAME.as_ptr(),
        ];

        let device_create_info = ash::vk::DeviceCreateInfo::default()
            .queue_create_infos(&queue_info)
            .enabled_extension_names(&extensions);

        let device = unsafe { instance.create_device(physical_device, &device_create_info, None) }?;

        Ok((device, queue_family_index))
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
                DebugUtilsMessageSeverityFlagsEXT::VERBOSE => {
                    tracing::trace!(target: "vulkan", %message_id_name, message_id_number, message_type, %message)
                }
                DebugUtilsMessageSeverityFlagsEXT::INFO => {
                    tracing::debug!(target: "vulkan", %message_id_name, message_id_number, message_type, %message)
                }
                DebugUtilsMessageSeverityFlagsEXT::WARNING => {
                    tracing::warn!(target: "vulkan", %message_id_name, message_id_number, message_type, %message)
                }
                DebugUtilsMessageSeverityFlagsEXT::ERROR => {
                    tracing::error!(target: "vulkan", %message_id_name, message_id_number, message_type, %message)
                }
                // Rather this over unreachable!.
                _ => tracing::debug!(target: "vulkan", %message_id_name, message_id_number, message_type, %message),
            }

            ash::vk::FALSE
        }
    }
}

impl Drop for VulkanHandle {
    // FIXME: both descriptor set, pipeline, and descriptor pool, image views etc.? basically
    // anything where `create_` was used.
    fn drop(&mut self) {
        // SAFETY: Child objects have been destroyed.
        unsafe { self.logical_device.destroy_device(None) };
        // SAFETY: Instance concurrently in use.
        unsafe { self.debug_instance.destroy_debug_utils_messenger(self.debug_callback, None) };
        // SAFETY: Entry still being held.
        unsafe { self.instance.destroy_instance(None) };
    }
}
