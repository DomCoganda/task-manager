#![allow(dead_code)]
use std::sync::{Arc, Mutex};
use crate::metrics::gpu::GpuDevice;
use crate::metrics::gpu_backends::windows_pdh::GpuEngineMap;
use crate::metrics::keys::GpuMetricKey;

pub struct IntelBackend {
    pub pdh_data: Arc<Mutex<GpuEngineMap>>,
    pub devices: Vec<GpuDevice>,
}

impl IntelBackend {
    pub fn new(devices: Vec<GpuDevice>, pdh_data: Arc<Mutex<GpuEngineMap>>) -> Self {
        Self { devices, pdh_data }
    }

    pub fn refresh(&mut self) {}

    pub fn get(&self, index: usize, key: GpuMetricKey) -> Option<f32> {
        match key {
            GpuMetricKey::Engine3D | GpuMetricKey::EngineCopy | GpuMetricKey::EngineVideoDecode | GpuMetricKey::EngineVideoEncode | GpuMetricKey::EngineVideoProcessing => {
                let device = self.devices.get(index)?;
                let luid = device.luid.as_deref()?;
                let map = self.pdh_data.lock().ok()?;
                map.get(luid)?.get(&key).copied()
            }
            GpuMetricKey::Utilization => {
                let device = self.devices.get(index)?;
                let luid = device.luid.as_deref()?;
                let map = self.pdh_data.lock().ok()?;
                map.get(luid)?.get(&GpuMetricKey::Engine3D).copied()
            }
            _ => {
                None
            }
        }
    }
}