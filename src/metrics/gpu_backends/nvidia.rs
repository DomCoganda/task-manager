use nvml_wrapper::enum_wrappers::device::TemperatureSensor;
use nvml_wrapper::Nvml;
use crate::metrics::keys::GpuMetricKey;
use crate::metrics::gpu::GpuDevice;
use crate::metrics::gpu_backends::windows_pdh::GpuEngineMap;


#[allow(dead_code)]
pub struct NvidiaBackend {
    nvml: Nvml,
    pub last_values: Vec<std::collections::HashMap<GpuMetricKey, f32>>,
    devices: Vec<GpuDevice>,
    pdh_data: std::sync::Arc<std::sync::Mutex<GpuEngineMap>>,
}

impl NvidiaBackend {
    pub fn new(devices: Vec<GpuDevice>, pdh_data: std::sync::Arc<std::sync::Mutex<GpuEngineMap>>) -> Option<Self> {
        let nvml = Nvml::init().ok()?;
        let count = devices.len();
        let last_values = (0..count).map(|_| std::collections::HashMap::new()).collect();
        Some(NvidiaBackend { nvml, last_values, devices, pdh_data })
    }

    pub fn refresh(&mut self) {
        for i in 0..self.last_values.len() {
            let Ok(device) = self.nvml.device_by_index(i as u32) else { continue; };

            // GPU utilization percentage
            let Ok(util) = device.utilization_rates() else { continue; };
            self.last_values[i].insert(GpuMetricKey::Utilization, util.gpu as f32);

            // VRAM used and total in GB
            let Ok(mem) = device.memory_info() else { continue; };
            self.last_values[i].insert(GpuMetricKey::MemoryUsed, mem.used as f32 / 1_073_741_824.0);
            self.last_values[i].insert(GpuMetricKey::MemoryTotal, mem.total as f32 / 1_073_741_824.0);

            // Temperature in Celsius
            let Ok(temp) = device.temperature(TemperatureSensor::Gpu) else { continue; };
            self.last_values[i].insert(GpuMetricKey::Temperature, temp as f32 );

            // Power draw in Watts
            let Ok(power) = device.power_usage() else { continue; };
            self.last_values[i].insert(GpuMetricKey::PowerDraw, power as f32 / 1000.0);

            // Video encoder utilization
            let Ok(enc) = device.encoder_utilization() else { continue; };
            self.last_values[i].insert(GpuMetricKey::EngineVideoEncode, enc.utilization as f32);

            // Video decoder utilization
            let Ok(dec) = device.decoder_utilization() else { continue; };
            self.last_values[i].insert(GpuMetricKey::EngineVideoDecode, dec.utilization as f32);
        }
    }

    pub fn get(&self, index: usize, key: GpuMetricKey) -> Option<f32> {
        match key {
            GpuMetricKey::Engine3D | GpuMetricKey::EngineCopy | GpuMetricKey::EngineVideoDecode | GpuMetricKey::EngineVideoEncode | GpuMetricKey::EngineVideoProcessing => {
                let device = self.devices.get(index)?;
                let luid = device.luid.as_deref()?;
                let map = self.pdh_data.lock().ok()?;
                map.get(luid)?.get(&key).copied()
            }
            _ => {
                self.last_values.get(index)?.get(&key).copied()
            }
        }
    }
}