use kairos::{SignalBuffer,Signal};


#[allow(dead_code)]
#[derive(Clone)]
pub struct WifiInfo {
    pub send_history: SignalBuffer<f32>,
    pub receive_history: SignalBuffer<f32>,
    pub send_speed: Signal<f32>,
    pub receive_speed: Signal<f32>,
    pub signal_strength: Signal<f32>,
    pub ssid: Signal<String>,
    pub ipv4: Signal<String>,
    pub ipv6: Signal<String>,
    pub interface: Signal<String>,
    pub adapter: Signal<String>,
    pub protocol: Signal<String>,
    pub dns: Signal<String>,
    pub band_channel: Signal<String>,
    pub link_speed: Signal<f32>,
    pub total_sent: Signal<f32>,
    pub total_received: Signal<f32>,
}
use sysinfo::Networks;

pub(crate) fn get_send(networks: &Networks) -> Option<f32> {
    let total: u64 = networks.iter()
        .map(|(_, data)| data.transmitted())
        .sum();
    Some(total as f32 / 1024.0)  // bytes to KB
}

pub(crate) fn get_receive(networks: &Networks) -> Option<f32> {
    let total: u64 = networks.iter()
        .map(|(_, data)| data.received())
        .sum();
    Some(total as f32 / 1024.0)
}