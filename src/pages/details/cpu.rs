use kairos::{Component, Palette, Widget, Signal, SignalBuffer, hex, WidgetStyle, Scale};
use kairos::column;
use kairos::row;
use kairos::graph;
use kairos::button;
use kairos::spacer;
use kairos::widget_style;
use kairos::border;
use kairos::text;
use crate::components::stat_cell::StatCell;
use crate::metrics::platform_info::PlatformInfo;
use kairos::{symmetric, Symmetrical};
use kairos::Size::{Sm, Xs};
use kairos::BorderSides::All;

#[derive(Clone)]
pub struct CpuDetailPage {
    cpu_name: String,
    core_history: Vec<SignalBuffer<f32>>,
    aggregate_history: SignalBuffer<f32>,
    selected_core: Signal<Option<usize>>,
    core_count: usize,
    physical_core_count: usize,
    speed: Signal<f32>,
    uptime: Signal<f32>,
    processes: Signal<f32>,
    platform_info: PlatformInfo,
}

impl CpuDetailPage {
    pub fn new(
        cpu_name: String,
        core_history: Vec<SignalBuffer<f32>>,
        aggregate_history: SignalBuffer<f32>,
        core_count: usize,
        physical_core_count: usize,
        selected_core: Signal<Option<usize>>,
        speed: Signal<f32>,
        uptime: Signal<f32>,
        processes: Signal<f32>,
        platform_info: PlatformInfo,
    ) -> Self {
        CpuDetailPage{
            cpu_name,
            core_history,
            aggregate_history,
            selected_core,
            core_count,
            physical_core_count,
            speed,
            uptime,
            processes,
            platform_info,
        }
    }
}


impl Component for CpuDetailPage {
    fn build(&self, _palette: &Palette) -> Widget {
        let cpu_name = self.cpu_name.clone();
        let _speed = self.speed.get();
        let _uptime = self.uptime.get();
        let processes = self.processes.get();
        let core_utils: Vec<f32> = self.core_history
            .iter()
            .map(|buf| buf.read().last().copied().unwrap_or(0.0))
            .collect();
        let selected_core = self.selected_core.clone();
        let graph_data = match self.selected_core.get() {
            None => self.aggregate_history.read(),
            Some(i) => self.core_history[i].read(),
        };
        let utilization = graph_data.last().copied().unwrap_or(0.0);

        let subtitle = match self.selected_core.get() {
            None => "All Cores".to_string(),
            Some(i) => format!("Core {}", i),
        };
        let uptime_secs = self.uptime.get() as u64;
        let uptime_str = format!("{:02}:{:02}:{:02}",
                                 uptime_secs / 3600,
                                 (uptime_secs % 3600) / 60,
                                 uptime_secs % 60
        );
        let speed_ghz = self.speed.get() / 1000.0;

        let core_rows: Vec<Widget> = (0..self.core_history.len())
            .collect::<Vec<_>>()
            .chunks(4)
            .map(|chunk| {
                let buttons: Vec<Widget> = chunk.iter().map(|&i| {
                    let is_selected = selected_core.get() == Some(i);
                    let selected = selected_core.clone();
                    button![
                        on_press: {
                            if selected.get() == Some(i) {
                                selected.set(None);
                            } else {
                                selected.set(Some(i));
                            }
                        },
                        label: format!("CPU {} {:.0}%", i, core_utils[i]).as_str(),
                        width: Fill,
                        height: Custom(40.0),
                        padding: symmetric(
                            Symmetrical(Scale(Sm)),
                            Symmetrical(Scale(Xs)),
                        ),
                        style: widget_style![
                            background: hex("#000015",1.0),
                            border: border![
                                thickness: 1.5,
                                color: if is_selected { kairos::ColorSource::Palette(kairos::PaletteColor::Accent) } else { hex("#000015",1.0) },
                                sides: All,
                            ],
                        ],
                    ]
                }).collect();

                row![
                    width: Fill,
                    gap: Sm,
                    padding: none(),
                    children: buttons,
                ]
            })
            .collect();
        let base_freq = self.platform_info.base_frequency.clone().unwrap_or("-".to_string());
        let boost_freq = self.platform_info.boost_frequency.clone().unwrap_or("-".to_string());
        let governor = self.platform_info.governor.clone().unwrap_or("-".to_string());
        let l1 = self.platform_info.l1_cache.clone().unwrap_or("-".to_string());
        let l2 = self.platform_info.l2_cache.clone().unwrap_or("-".to_string());
        let l3 = self.platform_info.l3_cache.clone().unwrap_or("-".to_string());
        let virtualization = self.platform_info.virtualization.clone().unwrap_or("-".to_string());
        let sockets = self.platform_info.sockets.clone().unwrap_or("-".to_string());
        let threads = self.platform_info.threads_per_core.clone().unwrap_or("-".to_string());


        column![
            width: Fill,
            height: Fill,
            padding: all(Sm),
            background: Palette(Background),
            children![
                row![
                    width:Fill,
                    padding: symmetric(
                        Symmetrical(Scale(Sm)),
                        Symmetrical(Scale(Sm)),
                    ),
                    children![
                        column![
                            width:Fill,
                            height:Custom(75.0),
                            padding: none(),
                            children![
                                text![
                                    content: "CPU",
                                    style: H2,
                                ],
                                text![
                                    content: cpu_name.clone(),
                                    style: Label,
                                ],
                            ],
                        ],
                        spacer![
                            size: Fill,
                            orientation: Horizontal,
                        ],
                        column![
                            width:Shrink,
                            height:Custom(75.0),
                            padding: none(),
                            children![
                                text!(
                                    content: format!("{} cores", self.core_count),
                                    style: Body,
                                ),
                                text!(
                                    content: format!("{} threads", self.physical_core_count),
                                    style: Body,
                                ),
                            ],
                        ],
                    ],

                ],
                row![
                    width: Fill,
                    padding: all(Custom(5.0)),
                    children![
                        text![
                            content: format!("utilisation — {}", subtitle),
                        ],
                        spacer![
                            size: Fill,
                            orientation: Horizontal,
                        ],
                        text![
                            content: format!("{:.0}%", utilization),
                            color: Palette(Accent),
                        ],
                    ],
                ],
                graph![
                    data: graph_data,
                    width: Fill,
                    max: 100.0,
                    height: Custom(200.0),
                    fill_color: Palette(Accent),
                    fill_opacity: 0.05,
                    bg_color: hex("#000000",1.0),
                    bg_opacity: 1.0,
                    line_width: 5.0,
                ],
                column![
                    width: Fill,
                    height: Shrink,
                    gap: Custom(5.0),
                    padding: all(Md),
                    children: core_rows,
                ],
                row![
                    width: Fill,
                    height: Shrink,
                    padding: none(),
                    children![
                        //Right Column
                        column![
                            width: Fill,
                            height: Shrink,
                            children![
                                row![
                                    width: Fill,
                                    height: Shrink,
                                    padding: none(),
                                    children![
                                        stat_cell![
                                            title: "Utilisation",
                                            value: format!("{:.0}%", utilization),
                                        ],
                                        stat_cell![
                                            title: "Speed",
                                            value: format!("{:.2} GHz", speed_ghz),
                                        ],
                                        stat_cell![
                                            title: "Up time",
                                            value: uptime_str,
                                        ],
                                    ],
                                ],
                                row![
                                    width: Fill,
                                    height: Shrink,
                                    padding: none(),
                                    children![
                                        stat_cell![
                                            title: "Processes",
                                            value: format!("{:.0}", processes),
                                        ],
                                        stat_cell![
                                            title: "Threads ",
                                            value: threads,
                                        ],
                                        stat_cell![
                                            title: "Sockets",
                                            value: sockets,
                                        ],
                                    ],
                                ],

                                row![
                                    width: Fill,
                                    height: Shrink,
                                    padding: none(),
                                    children![
                                        stat_cell![
                                            title: "L1 cache",
                                            value: l1,
                                        ],
                                        stat_cell![
                                            title: "L2 cache ",
                                            value: l2,
                                        ],
                                        stat_cell![
                                            title: "L3 cache",
                                            value: l3,
                                        ],
                                    ],
                                ]
                            ],
                        ],
                        //Right Column
                        column![
                            width: Fill,
                            height: Shrink,
                            gap: Sm,
                            padding: none(),
                            children![
                                row![
                                    width: Fill,
                                    height: Shrink,
                                    padding: none(),
                                    children![
                                        stat_cell![
                                            title: "Base",
                                            value: base_freq,
                                        ],
                                        stat_cell![
                                            title: "Boost",
                                            value: boost_freq,
                                        ],
                                    ],
                                ],
                                row![
                                    width: Fill,
                                    height: Shrink,
                                    padding: none(),
                                    children![
                                        stat_cell![
                                            title: "Cores",
                                            value: format!("{}", self.physical_core_count),
                                        ],
                                        stat_cell![
                                            title: "Logical",
                                            value: format!("{}", self.core_count),
                                        ],
                                    ],
                                ],
                                row![
                                    width: Fill,
                                    height: Shrink,
                                    padding: none(),
                                    children![
                                        stat_cell![
                                            title: "Governor",
                                            value: governor,],
                                        stat_cell![
                                            title: "Virtualization",
                                            value: virtualization,
                                        ],
                                    ],
                                ],
                            ],
                        ]
                    ],
                ],
            ],
        ]
    }
}