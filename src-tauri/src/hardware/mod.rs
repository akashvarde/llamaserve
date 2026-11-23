//! Static hardware summary: CPU, RAM, NVIDIA GPU(s), VRAM, driver and CUDA version.
//!
//! Rule: every probe is independent and returns `Option`. A missing piece
//! (no NVIDIA card, no driver, a locked-down OS) only blanks that field.
//! It never fails the whole call and never panics.

use nvml_wrapper::{Nvml, cuda_driver_version_major, cuda_driver_version_minor};
use serde::Serialize;
use sysinfo::{CpuRefreshKind, MemoryRefreshKind, RefreshKind, System};

#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HardwareInfo {
    pub cpu: Option<String>,
    pub cpu_threads: Option<usize>,
    pub ram_total_bytes: Option<u64>,
    pub gpus: Vec<GpuInfo>,
    pub driver_version: Option<String>,
    /// Highest CUDA version the installed driver supports (e.g. "12.8").
    pub cuda_version: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GpuInfo {
    pub name: Option<String>,
    pub vram_total_bytes: Option<u64>,
}

/// Collects everything. Blocking (NVML init can take ~100 ms), so call it off the UI thread.
pub fn collect() -> HardwareInfo {
    let mut info = HardwareInfo::default();
    probe_cpu_ram(&mut info);
    probe_nvidia(&mut info);
    info
}

fn probe_cpu_ram(info: &mut HardwareInfo) {
    let refresh = RefreshKind::nothing()
        .with_cpu(CpuRefreshKind::nothing())
        .with_memory(MemoryRefreshKind::nothing().with_ram());

    let Ok(sys) = System::new_with_specifics(refresh) else {
        log::warn!("sysinfo: could not read CPU/RAM");
        return;
    };

    let cpus = sys.cpus();
    info.cpu = cpus
        .first()
        .map(|c| c.brand().trim().to_string())
        .filter(|s| !s.is_empty());
    info.cpu_threads = (!cpus.is_empty()).then_some(cpus.len());
    info.ram_total_bytes = Some(sys.total_memory()).filter(|&b| b > 0);
}

fn probe_nvidia(info: &mut HardwareInfo) {
    // Loads nvml.dll at runtime. No NVIDIA driver -> Err -> fields stay None.
    let nvml = match Nvml::init() {
        Ok(n) => n,
        Err(e) => {
            log::info!("NVML not available: {e}");
            return;
        }
    };

    info.driver_version = nvml.sys_driver_version().ok();
    info.cuda_version = nvml.sys_cuda_driver_version().ok().map(|v| {
        format!(
            "{}.{}",
            cuda_driver_version_major(v),
            cuda_driver_version_minor(v)
        )
    });

    let count = nvml.device_count().unwrap_or(0);
    for i in 0..count {
        let Ok(device) = nvml.device_by_index(i) else {
            continue;
        };
        info.gpus.push(GpuInfo {
            name: device.name().ok(),
            vram_total_bytes: device.memory_info().ok().map(|m| m.total),
        });
    }
}
