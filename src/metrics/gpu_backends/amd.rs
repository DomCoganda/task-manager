use crate::metrics::gpu::GpuDevice;
use crate::metrics::keys::GpuMetricKey;
use crate::metrics::gpu_backends::windows_pdh::GpuEngineMap;

pub struct AmdBackend {
    pub devices: Vec<GpuDevice>,
    pub last_values: Vec<std::collections::HashMap<GpuMetricKey, f32>>,
    pdh_data: std::sync::Arc<std::sync::Mutex<GpuEngineMap>>
}

impl AmdBackend {
    pub fn new(devices: Vec<GpuDevice>, pdh_data: std::sync::Arc<std::sync::Mutex<GpuEngineMap>>) -> Self {
        let count = devices.len();
        AmdBackend {
            devices,
            last_values: (0..count).map(|_| std::collections::HashMap::new()).collect(),
            pdh_data,
        }
    }

    pub fn refresh(&mut self) {
        for (i, device) in self.devices.iter().enumerate() {
            //GPU Busy Percent
            let path = format!("/sys/class/drm/{}/device/gpu_busy_percent", device.name);
            let Ok(contents) = std::fs::read_to_string(&path) else { continue; };
            let Ok(val) = contents.trim().parse::<f32>() else { continue; };
            self.last_values[i].insert(GpuMetricKey::Utilization, val);
            //GPU TEMP
            let path = format!("/sys/class/drm/{}/device/hwmon/hwmon0/temp1_input", device.name);
            let Ok(contents) = std::fs::read_to_string(&path) else { continue; };
            let Ok(val) = contents.trim().parse::<f32>() else { continue; };
            self.last_values[i].insert(GpuMetricKey::Temperature, val/1000.0);
            //GPU Power
            let path = format!("/sys/class/drm/{}/device/hwmon/hwmon0/power1_average", device.name);
            let Ok(contents) = std::fs::read_to_string(&path) else { continue; };
            let Ok(val) = contents.trim().parse::<f32>() else { continue; };
            self.last_values[i].insert(GpuMetricKey::PowerDraw, val/1_000_000.0);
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