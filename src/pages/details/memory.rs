
use crate::metrics::platform_info::PlatformInfo;
use crate::components::stat_cell::StatCell;
use kairos::{ Component, Palette, Widget, Signal, SignalBuffer,};
use kairos::column;
use kairos::canvas;
use kairos::row;
use kairos::graph;
use kairos::text;
use kairos::spacer;
use kairos::hex;

#[derive(Clone)]
pub struct MemoryDetailPage{
    memory_history: SignalBuffer<f32>,
    swap_history: SignalBuffer<f32>,
    memory_used: Signal<f32>,
    memory_available: Signal<f32>,
    memory_total: Signal<f32>,
    swap_used: Signal<f32>,
    swap_total: Signal<f32>,
    platform_info: PlatformInfo,
    memory_free: Signal<f32>,
}

impl MemoryDetailPage {
    pub fn new(
        memory_history: SignalBuffer<f32>,
        swap_history: SignalBuffer<f32>,
        memory_used: Signal<f32>,
        memory_available: Signal<f32>,
        memory_total: Signal<f32>,
        swap_used: Signal<f32>,
        swap_total: Signal<f32>,
        platform_info: PlatformInfo,
        memory_free: Signal<f32>,
    ) -> Self {
       MemoryDetailPage{
           memory_history,
           swap_history,
           memory_used,
           memory_available,
           memory_total,
           swap_used,
           swap_total,
           platform_info,
           memory_free,
       }
    }
}

impl Component for MemoryDetailPage {
    fn build(&self, _palette: &Palette) -> Widget {
        // Live values
        let memory_used = self.memory_used.get();
        let memory_available = self.memory_available.get();
        let memory_total = self.memory_total.get();
        let swap_used = self.swap_used.get();
        let swap_total = self.swap_total.get();
        let ram_data = self.memory_history.read();
        let swap_data = self.swap_history.read();
        let memory_free = self.memory_free.get();

        // Platform info
        let ram_total = self.platform_info.ram_total.clone().unwrap_or("-".to_string());
        let ram_type = self.platform_info.ram_type.clone().unwrap_or("-".to_string());
        let ram_speed = self.platform_info.ram_speed.clone().unwrap_or("-".to_string());
        let _ram_form_factor = self.platform_info.ram_form_factor.clone().unwrap_or("-".to_string());
        let ram_slots = self.platform_info.ram_slots.clone().unwrap_or("-".to_string());

        // Derived
        let spec_string = format!("{} {} · {}", ram_total, ram_type, ram_slots);
        let bar_total = 600.0f32;
        let used_w = if memory_total > 0.0 { memory_used / memory_total * bar_total } else { 0.0 };
        let standby = memory_available - memory_free;
        let standby_w = if memory_total > 0.0 { standby / memory_total * bar_total } else { 0.0 };
        let free_w = if memory_total > 0.0 { memory_free / memory_total * bar_total } else { 0.0 };
        let hw_w = (bar_total - used_w - standby_w - free_w).max(0.0);

        column![
            width: Fill,
            height: Fill,
            background: Palette(Background),
            padding: all(Sm),
            children![
                row![
                    width: Fill,
                    padding: none(),
                    children![
                        text![
                            content: "Memory",
                            style: H2,
                        ],
                        spacer![
                            size: Fill,
                            orientation: Horizontal,
                        ],
                        // how much GP of Ram * What kind of Ram * how many stick at what capacity
                        text![
                            content: spec_string,
                            style: H2,
                        ],
                    ],
                ],
                column![
                    width: Fill,
                    height: Fill,
                    padding: none(),
                    children![
                        row![
                            width: Fill,
                            padding: none(),
                            gap: Sm,
                            children![
                                canvas![
                                    width: Custom(12.0),
                                    height: Custom(12.0),
                                    background: hex("#1E3A8A", 1.0),
                                ],
                                text![
                                    content: "In use",
                                    style: Label,
                                ],
                                canvas![
                                    width: Custom(12.0),
                                    height: Custom(12.0),
                                    background: hex("#4B5EAA", 1.0),
                                ],
                                text![
                                    content: "Standby",
                                    style: Label,
                                ],
                                canvas![
                                    width: Custom(12.0),
                                    height: Custom(12.0),
                                    background: hex("#0A1628", 1.0),
                                ],
                                text![
                                    content: "Free",
                                    style: Label,
                                ],
                                canvas![
                                    width: Custom(12.0),
                                    height: Custom(12.0),
                                    background: hex("#2A2A3A", 1.0),
                                ],
                                text![
                                    content: "HW reserved",
                                    style: Label,
                                ],
                            ],
                        ],
                        row![
                            width: Fill,
                            height: Custom(16.0),
                            padding: none(),
                            gap: Custom(0.0),
                            children![
                                canvas![
                                    width: Custom(used_w),
                                    height: Custom(16.0),
                                    background: hex("#1E3A8A", 1.0),
                                ],
                                canvas![
                                    width: Custom(standby_w),
                                    height: Custom(16.0),
                                    background: hex("#4B5EAA", 1.0),
                                ],
                                canvas![
                                    width: Custom(free_w),
                                    height: Custom(16.0),
                                    background: hex("#4B5EAA", 1.0),
                                ],
                                canvas![
                                    width: Custom(hw_w),
                                    height: Custom(16.0),
                                    background: hex("#4B5EAA", 1.0),
                                ],
                            ],
                        ],
                        row![
                            width: Fill,
                            padding: all(Custom(5.0)),
                            children![
                                text![
                                    content: format!("% utilisation — RAM"),
                                ],
                                spacer![
                                    size: Fill,
                                    orientation: Horizontal,
                                ],
                                text![
                                    content: format!("{:.1} / {:.1} GB",
                                        memory_used,
                                        memory_total),
                                      color: hex("#00BFFF", 1.0),
                                ],
                            ],
                        ],
                        graph![
                            data: ram_data,
                            width: Fill,
                            max: 100.0,
                            height: Custom(250.0),
                            color: hex("#6CB4E4 ", 1.0),
                            fill_color: hex("#6CB4E4 ", 1.0),
                            fill_opacity: 0.05,
                            bg_color: hex("#000000", 1.0),
                            bg_opacity: 1.0,
                            line_width: 2.0,
                        ],
                        row![
                            width: Fill,
                            padding: all(Custom(5.0)),
                            children![
                                text![
                                    content: "% utilisation — swap",
                                ],
                                spacer![
                                    size: Fill,
                                    orientation: Horizontal,
                                ],
                                text![
                                    content: format!("{:.1} / {:.1} GB", swap_used, swap_total),
                                    color: hex("#00BFFF", 1.0),
                                ],
                            ],
                        ],
                        graph![
                            data: swap_data,
                            width: Fill,
                            max: 100.0,
                            height: Custom(200.0),
                            color: hex("#9B8EC4", 1.0),
                            fill_color: hex("#9B8EC4", 1.0),
                            fill_opacity: 0.05,
                            bg_color: hex("#000000", 1.0),
                            bg_opacity: 1.0,
                            line_width: 2.0,
                        ],
                        row![
                            width: Fill,
                            padding: none(),
                            children![
                                stat_cell![
                                    title: "In Use",
                                    value: format!("{:.1} GB", memory_used),
                                ],
                                stat_cell![
                                    title: "Available",
                                    value: format!("{:.1} GB", memory_available),
                                ],
                                stat_cell![
                                    title: "Swap used",
                                    value: format!("{:.1} GB", swap_used),
                                ],
                                stat_cell![
                                    title: "Speed",
                                    value: ram_speed,
                                ],
                            ],
                        ],
                    ],
                ],
            ],
        ]
    }
}