use sysinfo::{System, Disks, Networks};
use crate::metrics::keys::MetricKey;
use crate::metrics::MetricsSource;
use crate::metrics::gpu_backends::nvidia::NvidiaBackend;
use crate::metrics::gpu::GpuVendor;
use crate::metrics::gpu_backends::amd::AmdBackend;
use crate::metrics::gpu_backends::intel::IntelBackend;
use crate::metrics::platform_info::PlatformInfo;

pub(crate) struct SysinfoMetrics {
    pub system: System,
    pub disks: Disks,
    pub networks: Networks,
    pub nvidia: Option<NvidiaBackend>,
    pub amd: Option<AmdBackend>,
    pub intel: Option<IntelBackend>,
    pub platform_info: PlatformInfo,
}

impl SysinfoMetrics {

    /*
    pub fn new() -> Self {
        let platform_info = PlatformInfo::load();
        let pdh_map = start_pdh_thread();
        //Nvidia Gpu Devices
        let nvidia_devices: Vec<_> = platform_info.gpus.iter()
            .filter(|g| matches!(g.vendor, GpuVendor::Nvidia))
            .cloned()
            .collect();
        let nvidia = if !nvidia_devices.is_empty() {
            NvidiaBackend::new(nvidia_devices, std::sync::Arc::clone(&pdh_map))
        } else {
            None
        };
        //AMD Gpu Devices
        let amd_devices: Vec<_> = platform_info.gpus.iter()
            .filter(|g| matches!(g.vendor, GpuVendor::Amd))
            .cloned()
            .collect();
        let amd = if !amd_devices.is_empty() {
            Some(AmdBackend::new(amd_devices, std::sync::Arc::clone(&pdh_map)))
        } else {
            None
        };
        //Intel Gpu Device
        let intel_devices: Vec<_> = platform_info.gpus.iter()
            .filter(|g| matches!(g.vendor, GpuVendor::Intel))
            .cloned()
            .collect();
        let intel = if !intel_devices.is_empty() {
            Some(IntelBackend::new(intel_devices, std::sync::Arc::clone(&pdh_map)))
        } else {
            None
        };

        SysinfoMetrics {
            system: System::new_all(),
            disks: Disks::new_with_refreshed_list(),
            networks: Networks::new_with_refreshed_list(),
            nvidia,
            amd,
            intel,
            platform_info,
        }
    }
     */

    pub fn new_without_gpu() -> Self {
        let platform_info = PlatformInfo::load();
        SysinfoMetrics {
            system: System::new_all(),
            disks: Disks::new_with_refreshed_list(),
            networks: Networks::new_with_refreshed_list(),
            nvidia: None,
            amd: None,
            intel: None,
            platform_info: platform_info.clone(),
        }
    }
}

impl MetricsSource for SysinfoMetrics {
    fn refresh(&mut self) {
        self.system.refresh_all();
        self.disks.refresh(true);
        self.networks.refresh(true);
        //Nvidia refresh
        if let Some(nvidia) = &mut self.nvidia {
            nvidia.refresh();
        }
        //AMD refresh
        if let Some(amd) = &mut self.amd {
            amd.refresh();
        }
        //Intel refresh
        if let Some(intel) = &mut self.intel {
            intel.refresh();
        }
    }
    fn get(&self, key:MetricKey) -> Option<f32> {
        match key {
            //Cpu Performance
            MetricKey::CpuAggregate => super::cpu::get_usage(&self.system),
            MetricKey::CpuCore(index) => super::cpu::get_current(&self.system,index),
            MetricKey::CpuSpeed => self.system.cpus().first().map(|cpu| cpu.frequency() as f32),
            MetricKey::CpuUptime => Some(System::uptime() as f32),
            MetricKey::ProcessCount => Some(self.system.processes().len() as f32),
            //Memory Performance
            MetricKey::MemoryUsed => super::memory::get_used(&self.system),
            MetricKey::MemoryFree => super::memory::get_free(&self.system),
            MetricKey::MemoryAvailable => super::memory::get_available(&self.system),
            MetricKey::MemoryTotal => super::memory::get_total(&self.system),
            MetricKey::SwapUsed => super::memory::get_swap_used(&self.system),
            MetricKey::SwapTotal => super::memory::get_swap_total(&self.system),
            //Disk Performance
            MetricKey::DiskReadBytes(i) => super::disk::get_read(&self.disks, i),
            MetricKey::DiskWriteBytes(i) => super::disk::get_write(&self.disks, i),
            //Wifi Performance
            MetricKey::WifiSendBytes => super::wifi::get_send(&self.networks),
            MetricKey::WifiReceiveBytes => super::wifi::get_receive(&self.networks),
            //GPU Performance
            MetricKey::GpuMetric(i, key) => {
                let vendor = self.platform_info.gpus.get(i)?.vendor.clone();
                match vendor {
                    GpuVendor::Nvidia => {
                        let local_index = self.platform_info.gpus[..i]
                            .iter()
                            .filter(|g| matches!(g.vendor, GpuVendor::Nvidia))
                            .count();
                        if let Some(nvidia) = &self.nvidia {
                            nvidia.get(local_index, key)
                        } else {
                            None
                        }
                    },
                    GpuVendor::Amd => {
                        let local_index = self.platform_info.gpus[..i]
                            .iter()
                            .filter(|g| matches!(g.vendor, GpuVendor::Amd))
                            .count();
                        if let Some(amd) = &self.amd {
                            amd.get(local_index, key)
                        } else {
                            None
                        }
                    },
                    GpuVendor::Intel => {
                        let local_index = self.platform_info.gpus[..i]
                            .iter()
                            .filter(|g| matches!(g.vendor, GpuVendor::Intel))
                            .count();
                        if let Some(intel) = &self.intel {
                            intel.get(local_index, key)
                        } else {
                            None
                        }
                    },
                    _ => None,
                }
            },
            _ => None,
        }
    }

    fn get_string(&self, key: MetricKey) -> Option<String> {
        match key {
            MetricKey::CpuName => {
                self.system.cpus().first().map(|cpu| cpu.brand().to_string())
            },
            _ => None,
        }
    }
    fn core_count(&self) -> usize {
        self.system.cpus().len()
    }

    fn physical_core_count(&self) -> usize {
        self.system.physical_core_count().unwrap_or(0)
    }
}