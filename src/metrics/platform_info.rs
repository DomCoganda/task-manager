use crate::metrics::gpu::GpuDevice;
use crate::metrics::gpu_backends::windows_pdh::get_vendor_luids;

#[derive(Clone)]
pub struct DiskDevice {
    pub name: String,
    pub kind: String,
    pub size: String,
    pub device_path: String,
}
#[derive(Clone)]
pub struct PlatformInfo {
    //CPU Details
    pub base_frequency: Option<String>,
    pub boost_frequency: Option<String>,
    pub governor: Option<String>,
    pub l1_cache: Option<String>,
    pub l2_cache: Option<String>,
    pub l3_cache: Option<String>,
    pub virtualization: Option<String>,
    pub sockets: Option<String>,
    pub threads_per_core: Option<String>,
    //Memory Details
    pub ram_type: Option<String>,
    pub ram_speed: Option<String>,
    pub ram_form_factor: Option<String>,
    pub ram_total: Option<String>,
    pub ram_slots: Option<String>,
    //Disk Details
    pub disks: Vec<DiskDevice>,
    //GPU Details
    pub gpus: Vec<GpuDevice>,

}
static PLATFORM_INFO: std::sync::OnceLock<PlatformInfo> = std::sync::OnceLock::new();
#[allow(dead_code)]
impl PlatformInfo {


    pub fn load() -> &'static PlatformInfo {
        PLATFORM_INFO.get_or_init(|| Self::compute())
    }

    pub fn compute() -> Self {
        #[cfg(target_os = "windows")]{
            use winreg::RegKey;
            use winreg::enums::*;
            use sysinfo::System;
            let sys = System::new_all();

            //Cpu Details
            let cpu = sys.cpus().first();
            let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
            let cpu_reg = hklm.open_subkey("HARDWARE\\DESCRIPTION\\System\\CentralProcessor\\0").ok();
            let virtualization = {
                let vendor: Option<String> = cpu_reg.as_ref()
                    .and_then(|k| k.get_value("VendorIdentifier").ok());
                vendor.map(|v| {
                    if v.contains("Intel") { "VT-x".to_string() }
                    else if v.contains("AMD") { "AMD-V".to_string() }
                    else { "Unknown".to_string() }
                })
            };
            let mhz: Option<u32> = cpu_reg.as_ref().and_then(|k| k.get_value("~MHz").ok());

            let base_frequency = cpu.map(|c| format!("{:.1} GHz", c.frequency() as f64 / 1000.0));
            let boost_frequency = mhz.map(|m| format!("{:.1} GHz", m as f64 / 1000.0));
            let threads_per_core = if sys.physical_core_count().unwrap_or(0) > 0 {
                Some(format!("{}", sys.cpus().len() / sys.physical_core_count().unwrap_or(1)))
            } else {
                None
            };
            let sockets = Some("1".to_string()); // most consumer machines have 1

            let l1: Option<u32> = cpu_reg.as_ref().and_then(|k| k.get_value("L1CacheSize").ok());
            let l2: Option<u32> = cpu_reg.as_ref().and_then(|k| k.get_value("L2CacheSize").ok());
            let l3: Option<u32> = cpu_reg.as_ref().and_then(|k| k.get_value("L3CacheSize").ok());

            let l1_cache = l1.map(|v| format!("{} KB", v));
            let l2_cache = l2.map(|v| format!("{} KB", v));
            let l3_cache = l3.map(|v| format!("{} KB", v));

            let power = hklm.open_subkey(
                "SYSTEM\\CurrentControlSet\\Control\\Power\\User\\PowerSchemes"
            ).ok();
            let active_scheme: Option<String> = power.as_ref()
                .and_then(|k| k.get_value("ActivePowerScheme").ok());
            let governor = active_scheme.map(|_| "Balanced".to_string());

            //Memory Details
            let ram_type = None;
            let ram_speed = None;
            let ram_form_factor = None;
            let ram_total = None;
            let ram_slots = None;

            //Disk Details
            use sysinfo::Disks;
            let disks = Disks::new_with_refreshed_list()
                .iter()
                .map(|d| DiskDevice {
                    name: d.name().to_string_lossy().to_string(),
                    kind: format!("{:?}", d.kind()),
                    size: format!("{:.0} GB", d.total_space() as f64 / 1_073_741_824.0),
                    device_path: d.mount_point().to_string_lossy().to_string(),
                })
                .collect();

            //GPU Details
            let gpus = {
                use crate::metrics::gpu::{GpuDevice, GpuVendor};
                let mut devices = vec![];
               let video_reg = hklm.open_subkey(
                    "SYSTEM\\CurrentControlSet\\Control\\Class\\{4d36e968-e325-11ce-bfc1-08002be10318}"
                ).ok();
                if let Some(reg) = video_reg {
                    for subkey in reg.enum_keys().flatten() {
                        if let Ok(card) = reg.open_subkey(&subkey) {
                            let name: Option<String> = card.get_value("DriverDesc").ok();
                            let luid: Option<u64> = card.get_value("AdapterLuid").ok();
                            let _luid_str = luid.map(|v| {
                                let high = (v >> 32) as u32;
                                let low = v as u32;
                                format!("luid_0x{:08x}_0x{:08x}", high, low)
                            });
                            let vram: Option<u64> = card.get_value("HardwareInformation.MemorySize").ok();
                            let dedicated = vram.map(|v| v > 0).unwrap_or(false);
                            if let Some(name) = name {
                                let vendor = if name.contains("NVIDIA") { GpuVendor::Nvidia }
                                else if name.contains("AMD") || name.contains("Radeon") { GpuVendor::Amd }
                                else if name.contains("Intel") { GpuVendor::Intel }
                                else { GpuVendor::Unknown };
                                devices.push(GpuDevice { name, vendor, index: devices.len(), luid: None, dedicated, dedicated_memory_history: vec![] });
                            }
                        }
                    }
                }
                devices.sort_by_key(|d| match d.vendor {
                    GpuVendor::Intel => 0,
                    GpuVendor::Amd => 1,
                    GpuVendor::Nvidia => 2,
                    GpuVendor::Unknown => 3,
                });

                let (nvidia_luids, other_luids) = get_vendor_luids();
                let mut nvidia_idx = 0;
                let mut other_idx = 0;
                for device in devices.iter_mut() {
                    match device.vendor {
                        GpuVendor::Nvidia => {
                            device.luid = nvidia_luids.get(nvidia_idx).cloned();
                            nvidia_idx += 1;
                        }
                        _ => {
                            device.luid = other_luids.get(other_idx).cloned();
                            other_idx += 1;
                        }
                    }
                }

                for d in &devices {
                    eprintln!("ASSIGNED - GPU: {} | LUID: {:?}", d.name, d.luid);
                }
                devices
            };

            return PlatformInfo {
                base_frequency,
                boost_frequency,
                governor,
                l1_cache,
                l2_cache,
                l3_cache,
                virtualization,
                sockets,
                threads_per_core,
                ram_type,
                ram_speed,
                ram_form_factor,
                ram_total,
                ram_slots,
                disks,
                gpus,
            };
        }


        // fallback for Linux/macOS
        #[cfg(not(target_os = "windows"))]
        PlatformInfo {
            //Cpu Details
            base_frequency: Self::base_frequency(),
            boost_frequency: Self::boost_frequency(),
            governor: Self::governor(),
            l1_cache: Self::l1_cache(),
            l2_cache: Self::l2_cache(),
            l3_cache: Self::l3_cache(),
            virtualization: Self::virtualization(),
            sockets: Self::sockets(),
            threads_per_core: Self::threads_per_core(),

            //Memory Details
            ram_type: None,
            ram_speed: None,
            ram_form_factor: None,
            ram_total: None,
            ram_slots: None,

            //Disk Details
            disks: vec![],

            //GPU Details
            gpus: Self::detect_gpus(),
        }
    }

    pub fn base_frequency() -> Option<String> {
        #[cfg(target_os = "linux")]
        {
            std::fs::read_to_string(
                "/sys/devices/system/cpu/cpu0/cpufreq/cpuinfo_min_freq"
            ).ok().map(|s| {
                let khz: u64 = s.trim().parse().unwrap_or(0);
                format!("{:.1} GHz", khz as f64 / 1_000_000.0)
            })
        }
        #[cfg(not(any(target_os = "linux", )))]
        { None }
    }

    pub fn boost_frequency() -> Option<String> {
        #[cfg(target_os = "linux")]
        {
            std::fs::read_to_string(
                "/sys/devices/system/cpu/cpu0/cpufreq/cpuinfo_max_freq"
            ).ok().map(|s| {
                let khz: u64 = s.trim().parse().unwrap_or(0);
                format!("{:.1} GHz", khz as f64 / 1_000_000.0)
            })
        }
        #[cfg(not(any(target_os = "linux", )))]
        { None }
    }
    pub fn governor() -> Option<String> {
        #[cfg(target_os = "linux")]
        {
            std::fs::read_to_string(
                "/sys/devices/system/cpu/cpu0/cpufreq/scaling_governor"
            ).ok()
        }
        #[cfg(not(any(target_os = "linux")))]
        { None }
    }
    pub fn l1_cache() -> Option<String> {
        #[cfg(target_os = "linux")]
        {
            std::fs::read_to_string(
                "/sys/devices/system/cpu/cpu0/cache/index0/size"
            ).ok()
        }
        #[cfg(not(any(target_os = "linux")))]
        { None }
    }
    pub fn l2_cache() -> Option<String> {
        #[cfg(target_os = "linux")]
        {
            std::fs::read_to_string(
                "/sys/devices/system/cpu/cpu0/cache/index1/size"
            ).ok()
        }
        #[cfg(not(any(target_os = "linux")))]
        { None }
    }
    pub fn l3_cache() -> Option<String> {
        #[cfg(target_os = "linux")]
        {
            std::fs::read_to_string(
                "/sys/devices/system/cpu/cpu0/cache/index2/size"
            ).ok()
        }
        #[cfg(not(any(target_os = "linux")))]
        { None }
    }
    pub fn threads_per_core() -> Option<String> {
        #[cfg(target_os = "linux")]
        {
            std::fs::read_to_string(
                "/sys/devices/system/cpu/cpu0/topology/threads_per_core"
            ).ok()
        }
        #[cfg(not(any(target_os = "linux")))]
        { None }
    }
    pub fn sockets() -> Option<String> {
        #[cfg(target_os = "linux")]
        {
            std::fs::read_to_string(
                "/sys/devices/system/cpu/cpu0/topology/physical_package_id"
            ).ok()
        }
        #[cfg(not(any(target_os = "linux")))]
        { None }
    }
    pub fn virtualization() -> Option<String> {
        #[cfg(target_os = "linux")]
        {
            std::fs::read_to_string("/proc/cpuinfo").ok().and_then(|s| {
                for line in s.lines() {
                    if line.starts_with("flags") {
                        if line.contains("vmx") {
                            return Some("VT-x".to_string());
                        } else if line.contains("svm") {
                            return Some("AMD-V".to_string());
                        }
                    }
                }
                None
            })
        }
        #[cfg(not(any(target_os = "linux")))]
        { None }
    }

    pub fn detect_gpus() -> Vec<GpuDevice> {
        #[cfg(target_os = "linux")]
        {
            let mut devices = vec![];
            if let Ok(entries) = std::fs::read_dir("/sys/class/drm") {
                for entry in entries.flatten() {
                    let name = entry.file_name().to_string_lossy().to_string();
                    if !name.starts_with("card") || name.contains('-') { continue; }
                    let vendor_path = entry.path().join("device/vendor");
                    if let Ok(vendor_str) = std::fs::read_to_string(&vendor_path) {
                        let vendor = match vendor_str.trim() {
                            "0x10de" => GpuVendor::Nvidia,
                            "0x1002" => GpuVendor::Amd,
                            "0x8086" => GpuVendor::Intel,
                            _ => GpuVendor::Unknown,
                        };
                        devices.push(GpuDevice { name, vendor, index: devices.len(), luid: None, dedicated: matches!(vendor, GpuVendor::Nvidia) });
                    }
                }
            }
            devices
        }
        #[cfg(not(target_os = "linux"))]
        { vec![] }
    }
}