use crate::metrics::keys::MetricKey;

pub mod keys;
pub mod sysinfo;
pub mod cpu;
pub mod memory;
pub mod disk;
pub mod gpu;
pub mod wifi;
pub mod platform_info;
pub mod gpu_backends;
pub mod process;

pub trait MetricsSource {
    fn refresh(&mut self);
    fn get(&self, key: MetricKey) -> Option<f32>;
    fn get_string(&self, _key: MetricKey) -> Option<String> {
        None
    }
    fn core_count(&self) -> usize;
    fn physical_core_count(&self) -> usize { 0 }
}