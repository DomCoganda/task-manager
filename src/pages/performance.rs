#![allow(unused_macros)]


use kairos::{component, Component, Palette, Widget, Signal, SignalBuffer, hex, Switcher};
use kairos::column;
use kairos::row;
use kairos::text;
use kairos::switcher;

use crate::components::graph_card::GraphCard;
use crate::metrics::keys::GpuMetricKey;
use crate::metrics::platform_info::PlatformInfo;
use crate::pages::details::cpu::CpuDetailPage;
use crate::pages::details::disk::DiskDetailPage;
use crate::pages::details::gpu::GpuDetailPage;
use crate::pages::details::memory::MemoryDetailPage;
use crate::pages::details::wifi::WifiDetailPage;



#[derive(Clone)]
pub struct CpuInfo {
    pub speed: Signal<f32>,
    pub uptime: Signal<f32>,
    pub processes: Signal<f32>,
    pub selected_core: Signal<Option<usize>>,
    pub cpu_name: String,
    pub physical_core_count: usize,
    pub core_count: usize,
    pub platform_info: PlatformInfo,
    pub aggregate: SignalBuffer<f32>,
    pub core_histories: Vec<SignalBuffer<f32>>,
}

#[derive(Clone)]
pub struct MemoryInfo {
    pub memory_used: Signal<f32>,
    pub memory_available: Signal<f32>,
    pub memory_total: Signal<f32>,
    pub swap_used: Signal<f32>,
    pub swap_total: Signal<f32>,
    pub platform_info: PlatformInfo,
    pub ram_history: SignalBuffer<f32>,
    pub swap_history: SignalBuffer<f32>,
    pub memory_free: Signal<f32>,
}

#[derive(Clone)]
pub struct DiskInfo {
    pub read_history: Vec<SignalBuffer<f32>>,
    pub write_history: Vec<SignalBuffer<f32>>,
    pub read_speed: Vec<Signal<f32>>,
    pub write_speed: Vec<Signal<f32>>,
    pub platform_info: PlatformInfo,
}

#[derive(Clone)]
pub struct GpuInfo {
    pub platform_info: PlatformInfo,
    pub utilization: Vec<Signal<f32>>,
    pub memory_used: Vec<Signal<f32>>,
    pub memory_total: Vec<Signal<f32>>,
    pub temperature: Vec<Signal<f32>>,
    pub power_draw: Vec<Signal<f32>>,
    pub shared_memory_used: Vec<Signal<f32>>,
    pub shared_memory_total: Vec<Signal<f32>>,
    // Per-GPU engine histories
    pub engine_3d: Vec<SignalBuffer<f32>>,
    pub engine_copy: Vec<SignalBuffer<f32>>,
    pub engine_video_decode: Vec<SignalBuffer<f32>>,
    pub engine_video_encode: Vec<SignalBuffer<f32>>,
    pub engine_video_processing: Vec<SignalBuffer<f32>>,
    pub shared_memory_history: Vec<SignalBuffer<f32>>,
    pub dedicated_memory_history: Vec<SignalBuffer<f32>>,
    // Configurable graph slots per GPU (4 slots each)
    pub graph_slots: Vec<[Signal<GpuMetricKey>; 4]>,
}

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

#[derive(Copy, Clone, PartialEq, Debug)]
pub enum Details {
    Cpu,
    Memory,
    Disk(usize),
    Wifi,
    Gpu(usize),
}

#[component]
pub struct PerformancePage {
    active_details: Signal<Details>,
    cpu: CpuInfo,
    memory: MemoryInfo,
    disk: DiskInfo,
    wifi: WifiInfo,
    gpu: GpuInfo,
}


impl PerformancePage {
    pub fn new(
        cpu: CpuInfo,
        memory: MemoryInfo,
        disk: DiskInfo,
        active_details: Signal<Details>,
        wifi: WifiInfo,
        gpu: GpuInfo,
    ) -> Self {
        PerformancePage {
            active_details,
            cpu,
            memory,
            disk,
            wifi,
            gpu,
        }
    }
}



impl Component for PerformancePage {
    fn build(&self, _palette: &Palette) -> Widget {
        let _history = self.cpu.core_histories.clone();
        let _aggregate = self.cpu.aggregate.clone();
        let cpu_data = self.cpu.aggregate.read();
        let cpu_value = cpu_data.last().copied().unwrap_or(0.0);
        let _platform_info = PlatformInfo::load();
        let active_details = self.active_details.clone();
        let active_details_cpu = active_details.clone();
        let active_details_mem = active_details.clone();

        //CPU Details
        let cpu = self.cpu.clone();
        let cpu_name = cpu.cpu_name.clone();

        //Memory Details
        let memory = self.memory.clone();
        let mem_used = self.memory.memory_used.get();
        let mem_total = self.memory.memory_total.get();
        let mem_pct = if mem_total > 0.0 { (mem_used / mem_total * 100.0) as u32 } else { 0 };

        //Disk Details
        let disk = self.disk.clone();
        let disk_cards: Vec<Widget> = disk.platform_info.disks.iter().enumerate().map(|(i, d)| {
            let active_details_disk = active_details.clone();
            let read_buf = disk.read_history[i].clone();
            let disk_name = d.name.clone();
            let read_speed = disk.read_speed[i].clone();
            graph_card![
                active: active_details_disk.get() == Details::Disk(i),
                on_press: active_details_disk.set(Details::Disk(i)),
                title:  text![
                    content: "Disk",
                    style: H3,
                ],
                device: text![
                    content: disk_name.clone(),
                    style: Caption,
                ],
                value: format!("{:.0} MB/s", read_speed.get()),
                data: read_buf.clone(),
                width: Fill,
                fill_opacity: 0.05,
                color: hex("#32CD32", 1.0),
                fill_color: hex("#32CD32", 1.0),
            ].deferred()
        }).collect();

        //Wifi Details
        let wifi = self.wifi.clone();
        let active_details_wifi = active_details.clone();
        let wifi_send = wifi.send_speed.clone();
        let wifi_send_buf = wifi.send_history.clone();

        //GPU Details
        let gpu = self.gpu.clone();
        let gpu_cards: Vec<Widget> = gpu.platform_info.gpus.iter().enumerate().map(|(i, g)| {
            let active_details_gpu = active_details.clone();
            let util = gpu.utilization[i].clone();
            let engine_buf = gpu.engine_3d[i].clone();
            let gpu_name = g.name.clone();
            graph_card![
                active: active_details_gpu.get() == Details::Gpu(i),
                on_press: active_details_gpu.set(Details::Gpu(i)),
                title: text![
                    content: "GPU",
                    style: H3,
                ],
                device: text![
                    content: gpu_name.clone(),
                    style: Caption,
                ],
                value: format!("{:.0}%", util.get()),
                data: engine_buf.clone(),
                width: Fill,
                fill_opacity: 0.05,
                color: hex("#FF8C00", 1.0),
                fill_color: hex("#FF8C00", 1.0),
            ].deferred()
        }).collect();

        row!(
            padding: none(),
            width: Fill,
            height: Fill,
            background: hex("#000015",1.0),
            children![
              column![
                    padding: none(),
                    width: Custom(200.0),
                    children![
                        text![
                            content: "Performance",
                            style: H4,
                            color: Palette(Secondary),
                        ],
                        graph_card![
                            max: 100.0,
                            active: active_details_cpu.get() == Details::Cpu,
                            on_press: active_details_cpu.set(Details::Cpu),
                            title: text![
                                content: "CPU",
                                style: H3,
                            ],
                            device: text![
                                content: cpu_name.clone(),
                                style: Caption,
                            ],
                            value: format!("{:.0}%", cpu_value),
                            data: self.cpu.aggregate.clone(),
                            width: Fill,
                            fill_opacity: 0.05,
                        ],
                        graph_card![
                            max: 100.0,
                            active: active_details_mem.get() == Details::Memory,
                            on_press: active_details_mem.set(Details::Memory),
                            title: text![
                                content: "Memory",
                                style: H3,
                            ],
                            device: text![
                                content: "",
                                style: Caption,
                            ],
                            value: format!("{:.0}%", mem_pct),
                            data: self.memory.ram_history.clone(),
                            width: Fill,
                            fill_opacity: 0.05,
                            color: hex("#00BFFF",1.0),
                            fill_color: hex("#00BFFF",1.0),
                        ],
                        column![
                            padding: none(),
                            width: Fill,
                            height: Shrink,
                            children: disk_cards,
                        ],
                        graph_card![
                            active: active_details_wifi.get() == Details::Wifi,
                            on_press: active_details_wifi.set(Details::Wifi),
                            title: text![
                                content: "Wi-Fi",
                                style: H3,
                            ],
                            device: text![
                                content: "-",
                                style: Caption,
                            ],
                            value: format!("{:.0} kbps", wifi_send.get()),
                            data: wifi_send_buf.clone(),
                            width: Fill,
                            fill_opacity: 0.05,
                            color: hex("#9B8EC4", 1.0),
                            fill_color: hex("#9B8EC4", 1.0),
                        ],
                        column![
                            padding: none(),
                            width: Fill,
                            height: Shrink,
                            children: gpu_cards,
                        ],
                    ],
                ],
              switcher![
                    signal:self.active_details,
                    view![
                        Details::Cpu => {
                            let cpu = cpu.clone();
                            CpuDetailPage::new(
                                cpu.cpu_name.clone(),
                                cpu.core_histories.clone(),
                                cpu.aggregate.clone(),
                                cpu.core_count,
                                cpu.physical_core_count,
                                cpu.selected_core.clone(),
                                cpu.speed.clone(),
                                cpu.uptime.clone(),
                                cpu.processes.clone(),
                                cpu.platform_info.clone(),
                            ).deferred()
                        },
                        Details::Memory => {
                            let memory = memory.clone();
                            MemoryDetailPage::new(
                                memory.ram_history.clone(),
                                memory.swap_history.clone(),
                                memory.memory_used.clone(),
                                memory.memory_available.clone(),
                                memory.memory_total.clone(),
                                memory.swap_used.clone(),
                                memory.swap_total.clone(),
                                memory.platform_info.clone(),
                                memory.memory_free.clone(),
                            ).deferred()
                        },
                        Details::Disk(disk_index) => {
                            let disk = disk.clone();
                            DiskDetailPage::new(
                                disk_index,
                                disk.read_history[disk_index].clone(),
                                disk.write_history[disk_index].clone(),
                                disk.read_speed[disk_index].clone(),
                                disk.write_speed[disk_index].clone(),
                                disk.platform_info.clone(),
                            ).deferred()
                        },
                        Details::Wifi => {
                            let wifi = wifi.clone();
                            WifiDetailPage::new(wifi).deferred()
                        },
                        Details::Gpu(gpu_index) => {
                            let gpu = gpu.clone();
                            GpuDetailPage::new(gpu_index, gpu).deferred()
                        },
                    ]
                ],
            ],
        )

    }
}
