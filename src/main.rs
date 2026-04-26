//#![windows_subsystem = "windows"]
use kairos::{run, App, Component, Palette, Widget, Signal, SignalBuffer, ThemeSet, ThemeVariant, Dark, Switcher, icon_png};
use kairos::row;
use kairos::switcher;
use kairos::text;

use crate::components::sidebar::Sidebar;

use crate::metrics::sysinfo::SysinfoMetrics;
use crate::metrics::MetricsSource;
use crate::metrics::keys::{GpuMetricKey, MetricKey};
use crate::metrics::platform_info::PlatformInfo;
use crate::pages::performance::{Details, CpuInfo, MemoryInfo, PerformancePage, DiskInfo, WifiInfo, GpuInfo};
use crate::metrics::gpu::GpuMetrics;
use crate::metrics::process::{ProcessRow, ProcessGroup, SortColumn, group_processes};
use crate::pages::processes::{ProcessesInfo, ProcessesPage};

mod metrics;

#[macro_use]
mod components {

    #[macro_use]
    pub mod nav_button;
    #[macro_use]
    pub mod sidebar;
    #[macro_use]
    pub mod graph_card;
    #[macro_use]
    pub mod stat_cell;
    #[macro_use]
    pub mod processor_row;
    #[macro_use]
    pub mod context_menu;
}
mod pages {
    pub mod performance;
    pub mod details;
    pub mod processes;
}

struct TaskManager {
    theme: ThemeSet,
    variant: ThemeVariant,
    active_page: Signal<Page>,
    collapsed: Signal<bool>,
    active_details: Signal<Details>,
    cpu: CpuInfo,
    memory: MemoryInfo,
    disk: DiskInfo,
    wifi: WifiInfo,
    gpu: GpuInfo,
    processes: ProcessesInfo,
}

#[derive(Copy, Clone, PartialEq, Debug)]
pub enum Page {
    Performance,
    Processes,
    Services,
    Startup,
    Network,
    Settings,
}

impl Default for TaskManager {
    fn default() -> Self {
        let sys = SysinfoMetrics::new_without_gpu();
        let cpu_name = sys.get_string(MetricKey::CpuName)
            .unwrap_or_else(|| "Unknown CPU".to_string());
        let core_count = sys.core_count();
        let physical_core_count = sys.physical_core_count();
        let platform_info = PlatformInfo::load();
        let active_details = Signal::new(Details::Cpu);
        let disk_count = platform_info.disks.len();


        //Cpu Details
        let cpu = CpuInfo {
            aggregate: SignalBuffer::new(60),
            core_histories: (0..core_count).map(|_| SignalBuffer::new(60)).collect(),
            speed: Signal::new(0.0),
            uptime: Signal::new(0.0),
            processes: Signal::new(0.0),
            selected_core: Signal::new(None),
            cpu_name,
            physical_core_count,
            core_count,
            platform_info: platform_info.clone(),
        };

        //Memory Details
        let memory = MemoryInfo {
            ram_history: SignalBuffer::new(60),
            swap_history: SignalBuffer::new(60),
            memory_used: Signal::new(0.0),
            memory_available: Signal::new(0.0),
            memory_total: Signal::new(0.0),
            swap_used: Signal::new(0.0),
            swap_total: Signal::new(0.0),
            platform_info: platform_info.clone(),
            memory_free: Signal::new(0.0),
        };

        //Disk Details
        let disk = DiskInfo {
            read_history: (0..disk_count).map(|_| SignalBuffer::new(60)).collect(),
            write_history: (0..disk_count).map(|_| SignalBuffer::new(60)).collect(),
            read_speed: (0..disk_count).map(|_| Signal::new(0.0)).collect(),
            write_speed: (0..disk_count).map(|_| Signal::new(0.0)).collect(),
            platform_info: platform_info.clone(),
        };

        //Wifi Details
        let wifi = WifiInfo {
            send_history: SignalBuffer::new(60),
            receive_history: SignalBuffer::new(60),
            send_speed: Signal::new(0.0),
            receive_speed: Signal::new(0.0),
            signal_strength: Signal::new(0.0),
            ssid: Signal::new("-".to_string()),
            ipv4: Signal::new("-".to_string()),
            ipv6: Signal::new("-".to_string()),
            interface: Signal::new("-".to_string()),
            adapter: Signal::new("-".to_string()),
            protocol: Signal::new("-".to_string()),
            dns: Signal::new("-".to_string()),
            band_channel: Signal::new("-".to_string()),
            link_speed: Signal::new(0.0),
            total_sent: Signal::new(0.0),
            total_received: Signal::new(0.0),
        };

        //Gpu Details
        let gpu_count = platform_info.gpus.len();
        let gpu = GpuInfo {
            platform_info: platform_info.clone(),
            utilization: (0..gpu_count).map(|_| Signal::new(0.0)).collect(),
            memory_used: (0..gpu_count).map(|_| Signal::new(0.0)).collect(),
            memory_total: (0..gpu_count).map(|_| Signal::new(0.0)).collect(),
            temperature: (0..gpu_count).map(|_| Signal::new(0.0)).collect(),
            power_draw: (0..gpu_count).map(|_| Signal::new(0.0)).collect(),
            shared_memory_used: (0..gpu_count).map(|_| Signal::new(0.0)).collect(),
            shared_memory_total: (0..gpu_count).map(|_| Signal::new(0.0)).collect(),
            engine_3d: (0..gpu_count).map(|_| SignalBuffer::new(60)).collect(),
            engine_copy: (0..gpu_count).map(|_| SignalBuffer::new(60)).collect(),
            engine_video_decode: (0..gpu_count).map(|_| SignalBuffer::new(60)).collect(),
            engine_video_encode: (0..gpu_count).map(|_| SignalBuffer::new(60)).collect(),
            engine_video_processing: (0..gpu_count).map(|_| SignalBuffer::new(60)).collect(),
            shared_memory_history: (0..gpu_count).map(|_| SignalBuffer::new(60)).collect(),
            dedicated_memory_history: (0..gpu_count).map(|_| SignalBuffer::new(60)).collect(),
            graph_slots: (0..gpu_count).map(|_| [
                Signal::new(GpuMetricKey::Engine3D),
                Signal::new(GpuMetricKey::EngineCopy),
                Signal::new(GpuMetricKey::EngineVideoDecode),
                Signal::new(GpuMetricKey::EngineVideoProcessing),
            ]).collect(),
        };

        // clone for thread
        //CPU Info
        let cpu_buf = cpu.aggregate.clone();
        let core_bufs = cpu.core_histories.clone();
        let speed_sig = cpu.speed.clone();
        let uptime_sig = cpu.uptime.clone();
        let cpu_process_count_sig = cpu.processes.clone();
        //Memory Info
        let mem_buf = memory.ram_history.clone();
        let swap_buf = memory.swap_history.clone();
        let memory_used_sig = memory.memory_used.clone();
        let memory_available_sig = memory.memory_available.clone();
        let memory_total_sig = memory.memory_total.clone();
        let swap_used_sig = memory.swap_used.clone();
        let swap_total_sig = memory.swap_total.clone();
        let memory_free_sig = memory.memory_free.clone();
        //Disk Info
        let read_bufs: Vec<SignalBuffer<f32>> = disk.read_history.clone();
        let write_bufs: Vec<SignalBuffer<f32>> = disk.write_history.clone();
        let read_speed_sigs: Vec<Signal<f32>> = disk.read_speed.clone();
        let write_speed_sigs: Vec<Signal<f32>> = disk.write_speed.clone();
        //Wifi Info
        let send_buf = wifi.send_history.clone();
        let receive_buf = wifi.receive_history.clone();
        let send_speed_sig = wifi.send_speed.clone();
        let receive_speed_sig = wifi.receive_speed.clone();
        // GPU clones for thread
        let gpu_devices = gpu.platform_info.gpus.clone();
        let gpu_util_sigs: Vec<Signal<f32>> = gpu.utilization.clone();
        let gpu_mem_used_sigs: Vec<Signal<f32>> = gpu.memory_used.clone();
        let gpu_mem_total_sigs: Vec<Signal<f32>> = gpu.memory_total.clone();
        let gpu_temp_sigs: Vec<Signal<f32>> = gpu.temperature.clone();
        let gpu_power_sigs: Vec<Signal<f32>> = gpu.power_draw.clone();
        let gpu_3d_bufs: Vec<SignalBuffer<f32>> = gpu.engine_3d.clone();
        let gpu_encode_bufs: Vec<SignalBuffer<f32>> = gpu.engine_video_encode.clone();
        let gpu_decode_bufs: Vec<SignalBuffer<f32>> = gpu.engine_video_decode.clone();
        let gpu_copy_bufs: Vec<SignalBuffer<f32>> = gpu.engine_copy.clone();
        let gpu_video_processing_bufs: Vec<SignalBuffer<f32>> = gpu.engine_video_processing.clone();
        let gpu_shared_mem_bufs: Vec<SignalBuffer<f32>> = gpu.shared_memory_history.clone();
        let gpu_dedicated_mem_bufs: Vec<SignalBuffer<f32>> = gpu.dedicated_memory_history.clone();
        let process_list: Signal<Vec<ProcessRow>> = Signal::new(vec![]);
        let process_list_sig = process_list.clone();
        let groups: Signal<Vec<ProcessGroup>> = Signal::new(vec![]);
        let process_groups_sig = groups.clone();
        let processes = ProcessesInfo {
            processes: process_list,
            apps_collapsed: Signal::new(false),
            bg_collapsed: Signal::new(false),
            sort_column: Signal::new(SortColumn::Name),
            sort_desc: Signal::new(false),
            groups: groups,
            search: Signal::new(String::new()),
            context_menu: Signal::new(None),
            sidebar_collapsed: Signal::new(false),
        };

        std::thread::spawn(move || {
            let mut metrics = SysinfoMetrics::new_without_gpu();
            loop {
                metrics.refresh();
                //CPU Info
                if let Some(val) = metrics.get(MetricKey::CpuAggregate) { cpu_buf.push(val); }
                if let Some(used) = metrics.get(MetricKey::MemoryUsed) {
                    if let Some(total) = metrics.get(MetricKey::MemoryTotal) {
                        if total > 0.0 {
                            mem_buf.push(used / total * 100.0);
                        }
                    }
                }
                for (i, buf) in core_bufs.iter().enumerate() {
                    if let Some(val) = metrics.get(MetricKey::CpuCore(i)) { buf.push(val); }
                }
                if let Some(val) = metrics.get(MetricKey::CpuSpeed) { speed_sig.set(val); }
                if let Some(val) = metrics.get(MetricKey::CpuUptime) { uptime_sig.set(val); }
                if let Some(val) = metrics.get(MetricKey::ProcessCount) { cpu_process_count_sig.set(val); }
                //Memory Info
                if let Some(val) = metrics.get(MetricKey::SwapUsed) { swap_buf.push(val); }
                if let Some(val) = metrics.get(MetricKey::MemoryUsed) { memory_used_sig.set(val); }
                if let Some(val) = metrics.get(MetricKey::MemoryAvailable) { memory_available_sig.set(val); }
                if let Some(val) = metrics.get(MetricKey::MemoryTotal) { memory_total_sig.set(val); }
                if let Some(val) = metrics.get(MetricKey::SwapUsed) { swap_used_sig.set(val); }
                if let Some(val) = metrics.get(MetricKey::SwapTotal) { swap_total_sig.set(val); }
                if let Some(val) = metrics.get(MetricKey::MemoryFree) { memory_free_sig.set(val); }
                //Disk Info
                for i in 0..read_bufs.len() {
                    if let Some(val) = metrics.get(MetricKey::DiskReadBytes(i)) {
                        read_bufs[i].push(val);
                        read_speed_sigs[i].set(val);
                    }
                    if let Some(val) = metrics.get(MetricKey::DiskWriteBytes(i)) {
                        write_bufs[i].push(val);
                        write_speed_sigs[i].set(val);
                    }
                }
                //Wifi Info
                if let Some(val) = metrics.get(MetricKey::WifiSendBytes) {
                    send_buf.push(val);
                    send_speed_sig.set(val);
                }
                if let Some(val) = metrics.get(MetricKey::WifiReceiveBytes) {
                    receive_buf.push(val);
                    receive_speed_sig.set(val);
                }
                let proc_list: Vec<ProcessRow> = metrics.system.processes().values().map(|p| ProcessRow {
                    name: p.name().to_string_lossy().to_string(),
                    pid: p.pid().as_u32(),
                    cpu: p.cpu_usage(),
                    memory: p.memory(),
                    disk_read: p.disk_usage().read_bytes,
                    disk_write: p.disk_usage().written_bytes,
                    parent_pid: p.parent().map(|p| p.as_u32()),
                    exe: p.exe().map(|e| e.to_string_lossy().to_string()),
                }).collect();
                process_list_sig.set(proc_list.clone());
                let new_groups = group_processes(proc_list);
                let existing = process_groups_sig.get_clone();
                let merged: Vec<ProcessGroup> = new_groups.into_iter().map(|mut g| {
                    if let Some(old) = existing.iter().find(|e| e.name == g.name) {
                        g.expanded = old.expanded.clone();
                    }
                    g
                }).collect();
                process_groups_sig.set(merged);
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
        });

        std::thread::spawn(move || {
            let mut gpu_metrics = GpuMetrics::new(gpu_devices);
            loop {
                    gpu_metrics.refresh();
                for i in 0..gpu_util_sigs.len() {
                    if let Some(val) = gpu_metrics.get(i, GpuMetricKey::Utilization) {
                        gpu_util_sigs[i].set(val);
                    }
                    if let Some(val) = gpu_metrics.get(i,GpuMetricKey::Engine3D){
                        gpu_3d_bufs[i].push(val);
                    }
                    if let Some(val) = gpu_metrics.get(i, GpuMetricKey::MemoryUsed) {
                        gpu_mem_used_sigs[i].set(val);
                    }
                    if let Some(val) = gpu_metrics.get(i, GpuMetricKey::MemoryUsed) {
                        gpu_dedicated_mem_bufs[i].push(val);
                    }
                    if let Some(val) = gpu_metrics.get(i, GpuMetricKey::MemoryTotal) {
                        gpu_mem_total_sigs[i].set(val);
                    }
                    if let Some(val) = gpu_metrics.get(i, GpuMetricKey::Temperature) {
                        gpu_temp_sigs[i].set(val);
                    }
                    if let Some(val) = gpu_metrics.get(i, GpuMetricKey::PowerDraw) {
                        gpu_power_sigs[i].set(val);
                    }
                    if let Some(val) = gpu_metrics.get(i, GpuMetricKey::EngineVideoEncode) {
                        gpu_encode_bufs[i].push(val);
                    }
                    if let Some(val) = gpu_metrics.get(i, GpuMetricKey::EngineVideoDecode) {
                        gpu_decode_bufs[i].push(val);
                    }
                    if let Some(val) = gpu_metrics.get(i, GpuMetricKey::EngineCopy) {
                        gpu_copy_bufs[i].push(val);
                    }
                    if let Some(val) = gpu_metrics.get(i, GpuMetricKey::SharedMemoryUsed) {
                        gpu_shared_mem_bufs[i].push(val);
                    }
                    if let Some(val) = gpu_metrics.get(i, GpuMetricKey::EngineVideoProcessing) {
                        gpu_video_processing_bufs[i].push(val)
                    }
                }
                std::thread::sleep(std::time::Duration::from_millis(500));
            }
        });

        TaskManager {
            theme: ThemeSet::default(),
            variant: Dark,
            active_page: Signal::new(Page::Performance),
            collapsed: Signal::new(false),
            active_details,
            cpu,
            memory,
            disk,
            wifi,
            gpu,
            processes,
        }
    }
}

impl Component for TaskManager {
    fn build(&self, _palette: &Palette) -> Widget {
        let active_details = self.active_details.clone();
        let cpu_info = self.cpu.clone();
        let memory_info = self.memory.clone();
        let disk_info = self.disk.clone();
        let wifi_info = self.wifi.clone();
        let gpu_info = self.gpu.clone();
        let processes = self.processes.clone();

        row![
            padding: none(),
            width: Fill,
            height: Fill,
            gap: Custom(0.0),
            children![
                sidebar![
                    active_page: self.active_page,
                    collapsed: self.collapsed,
                ],
                switcher![
                    signal: self.active_page,
                    view![
                        Page::Performance => {
                            let cpu_info = cpu_info.clone();
                            let memory_info = memory_info.clone();
                            let active_details = active_details.clone();
                            let disk_info = disk_info.clone();
                            let wifi_info = wifi_info.clone();
                            let gpu_info = gpu_info.clone();
                            PerformancePage::new(cpu_info, memory_info, disk_info, active_details, wifi_info, gpu_info).deferred()

                        },
                        Page::Processes => {
                            let processes = processes.clone();
                            ProcessesPage::new(processes).deferred()
                        },
                        Page::Services => text![
                            content: "Services",
                        ],
                        Page::Startup => text![
                            content: "Startup",
                        ],
                        Page::Network => text![
                            content: "Network",
                        ],
                        Page::Settings => text![
                            content: "Settings",
                        ],
                    ]
                ]
            ],
        ]
    }
}

impl App for TaskManager {
    fn title(&self) -> &str { "Task Manager" }
    fn theme(&self) -> &ThemeSet { &self.theme }
    fn variant(&self) -> ThemeVariant { self.variant }
    fn icon(&self) -> Option<&'static [u8]> {
        Some(icon_png!("src/assets/logo.svg"))
    }

    fn min_size(&self) -> Option<(f32, f32)> {
        Some((1000.0, 600.0))
    }
}

fn main() {
    std::panic::catch_unwind(|| {
        run(TaskManager::default());
    }).unwrap_or_else(|_e| {
        //eprintln!("panic: {:?}", e);
        std::process::exit(1);
    });
}

