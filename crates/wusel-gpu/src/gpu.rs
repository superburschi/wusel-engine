//! wgpu device setup shared by the window and offscreen (screenshot) paths.

use std::cmp::Reverse;
use std::collections::BTreeMap;

use anyhow::{Context, Result};

#[derive(Clone)]
pub struct Gpu {
    pub instance: wgpu::Instance,
    pub adapter: wgpu::Adapter,
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    /// Card, interface and driver (for crash reports).
    pub name: String,
}

impl Gpu {
    pub fn new(
        compatible_surface: Option<&wgpu::Surface<'_>>,
        instance: wgpu::Instance,
    ) -> Result<Self> {
        Self::on(compatible_surface, instance, &|_| {})
    }

    /// `found`: is told which interface it will be, before anything is asked of the driver.
    pub fn on(
        compatible_surface: Option<&wgpu::Surface<'_>>,
        instance: wgpu::Instance,
        found: &dyn Fn(wgpu::Backend),
    ) -> Result<Self> {
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface,
            force_fallback_adapter: false,
            apply_limit_buckets: false,
        }))
        .context("no suitable GPU adapter")?;
        let info = adapter.get_info();
        found(info.backend);
        log::info!("GPU: {info:?}");
        let name = format!("{} ({:?}, {})", info.name, info.backend, info.driver);
        let (device, queue) =
            pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
                label: Some("wusel-engine"),
                // for finer pictures (fine.rs) and to know how long 3D takes, where the card has it
                required_features: adapter.features()
                    & (wgpu::Features::TEXTURE_COMPRESSION_BC | wgpu::Features::TIMESTAMP_QUERY),
                required_limits: wgpu::Limits::default().using_resolution(adapter.limits()),
                // (otherwise it takes 200 MB before there is anything, and more in such steps; and
                // with `MemoryUsage` still 64 MB for the next small picture)
                memory_hints: wgpu::MemoryHints::Manual { suballocated_device_memory_block_size: 8 << 20..16 << 20 },
                ..Default::default()
            }))?;
        Ok(Self {
            instance,
            adapter,
            device,
            queue,
            name,
        })
    }

    /// What fills the card's memory, for the log: all of it, and the most of it by name. `None` where the
    /// interface does not tell.
    pub fn memory(&self) -> Option<String> {
        let report = self.device.generate_allocator_report()?;
        let mut names: BTreeMap<&str, (u64, usize)> = BTreeMap::new();
        for one in &report.allocations {
            let (size, count) = names.entry(&one.name).or_default();
            *size += one.size;
            *count += 1;
        }
        let mut names: Vec<_> = names.into_iter().collect();
        names.sort_by_key(|(_, (size, _))| Reverse(*size));
        let mb = |bytes: u64| (bytes >> 20).to_string();
        let most: Vec<_> = names.iter().take(12).map(|(name, (size, count))| format!("{name} {} in {count}", mb(*size))).collect();
        Some(format!("{} MB used of {} MB: {}", mb(report.total_allocated_bytes), mb(report.total_reserved_bytes), most.join(", ")))
    }

    /// Instance for offscreen use, or for a window when given winit's display handle.
    pub fn instance(display: Option<Box<dyn wgpu::wgt::WgpuHasDisplayHandle>>) -> wgpu::Instance {
        Self::instance_of(display, None)
    }

    /// With these interfaces only. `None`: with those that the environment names, or that the
    /// system has first of all.
    pub fn instance_of(display: Option<Box<dyn wgpu::wgt::WgpuHasDisplayHandle>>, backends: Option<wgpu::Backends>) -> wgpu::Instance {
        let mut desc = match display {
            Some(d) => wgpu::InstanceDescriptor::new_with_display_handle_from_env(d),
            None => wgpu::InstanceDescriptor::new_without_display_handle_from_env(),
        };
        if let Some(backends) = backends.or(wgpu::Backends::from_env().is_none().then_some(wgpu::Backends::PRIMARY)) {
            desc.backends = backends;
        }
        wgpu::Instance::new(desc)
    }
}
