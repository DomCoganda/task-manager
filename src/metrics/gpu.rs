use kairos::SignalBuffer;
use crate::metrics::gpu_backends::amd::AmdBackend;
use crate::metrics::gpu_backends::intel::IntelBackend;
use crate::metrics::gpu_backends::nvidia::NvidiaBackend;
use crate::metrics::keys::{GpuMetricKey};
use crate::metrics::gpu_backends::windows_pdh::start_pdh_thread;

#[derive(Clone)]
pub enum GpuVendor {
    Nvidia,
    Amd,
    Intel,
    Unknown,
}

#[allow(dead_code)]
#[derive(Clone)]
pub struct GpuDevice {
    pub name: String,
    pub vendor: GpuVendor,
    pub index: usize,
    pub luid: Option<String>,
    pub dedicated: bool,
    pub dedicated_memory_history: Vec<SignalBuffer<f32>>,
}

pub struct GpuMetrics {
    pub nvidia: Option<NvidiaBackend>,
    pub amd: Option<AmdBackend>,
    pub intel: Option<IntelBackend>,
    pub gpus: Vec<GpuDevice>,
}

#[allow(dead_code)]
pub trait GpuBackend {
    fn refresh(&mut self);
    fn get(&self, index: usize, key: super::keys::GpuMetricKey) -> Option<f32>;
    fn devices(&self) -> Vec<GpuDevice>;
}



//Determines which Gpu the device has
impl GpuMetrics {
    //Nvidia Gpu Device
    pub fn new(gpus: Vec<GpuDevice>) -> Self {
        let pdh_map = start_pdh_thread();
        let nvidia_devices: Vec<_> = gpus.iter()
            .filter(|g| matches!(g.vendor, GpuVendor::Nvidia))
            .cloned()
            .collect();
        let nvidia = if !nvidia_devices.is_empty() {
            NvidiaBackend::new(nvidia_devices, std::sync::Arc::clone(&pdh_map))
        } else {
            None
        };
        //AMD Gpu Device
        let amd_devices: Vec<_> = gpus.iter()
            .filter(|g| matches!(g.vendor, GpuVendor::Amd))
            .cloned()
            .collect();
        let amd = if !amd_devices.is_empty() {
            Some(AmdBackend::new(amd_devices, std::sync::Arc::clone(&pdh_map)))
        } else {
            None
        };
        //Intel Gpu Device
        let intel_devices: Vec<_> = gpus.iter()
            .filter(|g| matches!(g.vendor, GpuVendor::Intel))
            .cloned()
            .collect();
        let intel = if !intel_devices.is_empty() {
            Some(IntelBackend::new(intel_devices, std::sync::Arc::clone(&pdh_map)))
        } else {
            None
        };

        GpuMetrics {
            nvidia,
            amd,
            intel,
            gpus
        }
    }
    pub fn refresh(&mut self) {
        if let Some(nvidia) = &mut self.nvidia { nvidia.refresh(); }
        if let Some(amd) = &mut self.amd { amd.refresh(); }
        if let Some(intel) = &mut self.intel { intel.refresh(); }
    }

    pub fn get(&self, i: usize, key: GpuMetricKey) -> Option<f32> {
        let vendor = self.gpus.get(i)?.vendor.clone();
        match vendor {
            GpuVendor::Nvidia => {
                let local_index = self.gpus[..i]
                    .iter()
                    .filter(|g| matches!(g.vendor, GpuVendor::Nvidia))
                    .count();
                if let Some(nvidia) = &self.nvidia {
                    nvidia.get(local_index, key)
                } else { None }
            },
            GpuVendor::Amd => {
                let local_index = self.gpus[..i]
                    .iter()
                    .filter(|g| matches!(g.vendor, GpuVendor::Amd))
                    .count();
                if let Some(amd) = &self.amd {
                    amd.get(local_index, key)
                } else { None }
            },
            GpuVendor::Intel => {
                let local_index = self.gpus[..i]
                    .iter()
                    .filter(|g| matches!(g.vendor, GpuVendor::Intel))
                    .count();
                if let Some(intel) = &self.intel {
                    intel.get(local_index, key)
                } else { None }
            },
            _ => None,
        }
    }
}