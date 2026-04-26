use crate::metrics::keys::GpuMetricKey;
use crate::pages::performance::GpuInfo;
use crate::components::stat_cell::StatCell;

use kairos::{hex, Component, Palette, Widget};
use kairos::column;
use kairos::graph;
use kairos::text;
use kairos::spacer;
use kairos::row;

#[derive(Clone)]
pub struct GpuDetailPage {
    index: usize,
    gpu: GpuInfo,
}

impl GpuDetailPage {
    pub fn new(index: usize, gpu: GpuInfo) -> Self {
        GpuDetailPage { index, gpu }
    }

    fn get_engine_data(&self, key: GpuMetricKey) -> Vec<f32> {
        let i = self.index;
        match key {
            GpuMetricKey::Engine3D => self.gpu.engine_3d[i].read(),
            GpuMetricKey::EngineCopy => self.gpu.engine_copy[i].read(),
            GpuMetricKey::EngineVideoDecode => self.gpu.engine_video_decode[i].read(),
            GpuMetricKey::EngineVideoEncode => self.gpu.engine_video_encode[i].read(),
            GpuMetricKey::EngineVideoProcessing => self.gpu.engine_video_processing[i].read(),
            _ => vec![],
        }
    }

    fn key_label(key: GpuMetricKey) -> &'static str {
        match key {
            GpuMetricKey::Engine3D => "3D",
            GpuMetricKey::EngineCopy => "Copy",
            GpuMetricKey::EngineVideoDecode => "Video Decode",
            GpuMetricKey::EngineVideoEncode => "Video Encode",
            GpuMetricKey::EngineVideoProcessing => "Video Processing",
            _ => "Unknown",
        }
    }

}

impl Component for GpuDetailPage {


    fn build(&self, _palette: &Palette) -> Widget {
        let gpu_device = &self.gpu.platform_info.gpus[self.index];
        let gpu_name = gpu_device.name.clone();
        let utilization = self.gpu.utilization[self.index].get();
        let memory_used = self.gpu.memory_used[self.index].get();
        let memory_total = self.gpu.memory_total[self.index].get();
        let temperature = self.gpu.temperature[self.index].get();
        let power_draw = self.gpu.power_draw[self.index].get();
        let shared_mem_used = self.gpu.shared_memory_used[self.index].get();
        let shared_mem_total = self.gpu.shared_memory_total[self.index].get();
        let shared_mem_data = self.gpu.shared_memory_history[self.index].read();
        let has_dedicated = memory_total > 0.0;

        // Graph slot data
        let slot_0_key = self.gpu.graph_slots[self.index][0].get();
        let slot_1_key = self.gpu.graph_slots[self.index][1].get();
        let slot_2_key = self.gpu.graph_slots[self.index][2].get();
        let slot_3_key = self.gpu.graph_slots[self.index][3].get();

        let slot_0_data = self.get_engine_data(slot_0_key);
        let slot_1_data = self.get_engine_data(slot_1_key);
        let slot_2_data = self.get_engine_data(slot_2_key);
        let slot_3_data = self.get_engine_data(slot_3_key);

        let gpu_color = hex("#FF8C00", 1.0);

        let mut memory_graphs: Vec<Widget> = vec![];

        if has_dedicated {
        memory_graphs.push(row![
            width: Fill,
            padding: all(Custom(5.0)),
            children![
                text![
                    content: "dedicated GPU memory",
                ],
                spacer![
                    size: Fill,
                    orientation: Horizontal,
                ],
                text![
                    content: format!("{:.1} / {:.1} GB", memory_used, memory_total),
                    color: gpu_color.clone(),
                ],
            ],
        ]);
        memory_graphs.push(graph![
                data: self.gpu.dedicated_memory_history[self.index].read(),
                width: Fill,
                height: Custom(80.0),
                color: gpu_color.clone(),
                fill_color: gpu_color.clone(),
                fill_opacity: 0.05,
                bg_color: hex("#000000", 1.0),
                bg_opacity: 1.0,
                line_width: 2.0,
            ]);
        }

        memory_graphs.push(row![
            width: Fill,
            padding: all(Custom(5.0)),
            children![
                text![
                    content: "shared GPU memory",
                ],
                spacer![
                    size: Fill,
                    orientation: Horizontal,
                ],
                text![
                    content: format!("{:.1} / {:.1} GB",shared_mem_used,
                    shared_mem_total),
                    color: gpu_color.clone(),
                ],
            ],
        ]);
        memory_graphs.push(graph![
            data: shared_mem_data,
            width: Fill,
            height: Custom(80.0),
            color: gpu_color.clone(),
            fill_color: gpu_color.clone(),
            fill_opacity: 0.05,
            bg_color: hex("#000000", 1.0),
            bg_opacity: 1.0,
            line_width: 2.0,
        ]);

        column![
            scrollable: false,
            width: Fill,
            height: Fill,
            background: Palette(Background),
            padding: all(Sm),
            children![
                // Header
                row![
                    width: Fill,
                    padding: none(),
                    children![
                        text![
                            content: format!("GPU {}",self.index),
                            style: H2,
                        ],
                        spacer![
                            size: Fill,
                            orientation: Horizontal,
                        ],
                        text![
                            content: gpu_name,
                            style: Label,
                        ],
                    ],
                ],
                // 2x2 graph grid
                row![
                    width: Fill,
                    height: Custom(200.0),
                    padding: none(),
                    children![
                        column![
                            scrollable: false,
                            width: Fill,
                            height: Fill,
                            padding: none(),
                            children![
                                row![
                                    padding: all(Custom(5.0)),
                                    children![
                                        text![
                                            content: Self::key_label(slot_0_key),
                                        ],
                                        spacer![
                                            size: Fill,
                                            orientation: Horizontal,
                                        ],
                                    ],
                                ],
                                graph![
                                    data: slot_0_data,
                                    width: Fill,
                                    height: Fill,
                                    max: 100.0,
                                    color: gpu_color.clone(),
                                    fill_color: gpu_color.clone(),
                                    fill_opacity: 0.05,
                                    bg_color: hex("#000000",1.0),
                                    bg_opacity: 1.0,
                                    line_width: 2.0,
                                ],
                            ],
                        ],
                        column![
                            scrollable: false,
                            width: Fill,
                            height: Fill,
                            padding: none(),
                            children![
                                row![
                                    padding: all(Custom(5.0)),
                                    children![
                                        text![
                                            content: Self::key_label(slot_1_key),
                                        ],
                                        spacer![
                                            size: Fill,
                                            orientation: Horizontal,
                                        ],
                                    ],
                                ],
                                graph![
                                    data: slot_1_data,
                                    width: Fill,
                                    height:Fill,
                                    max: 100.0,
                                    color: gpu_color.clone(),
                                    fill_color: gpu_color.clone(),
                                    fill_opacity: 0.05,
                                    bg_color: hex("#000000",1.0),
                                    bg_opacity: 1.0,
                                    line_width: 2.0,
                                ],
                            ],
                        ],
                    ],
                ],
                row![
                    width: Fill,
                    height: Custom(200.0),
                    padding: none(),
                    children![
                        column![
                            scrollable: false,
                            width: Fill,
                            height: Fill,
                            padding: none(),
                            children![
                                row![
                                    padding: all(Custom(5.0)),
                                    children![
                                        text![
                                            content: Self::key_label(slot_2_key),
                                        ],
                                        spacer![
                                            size: Fill,
                                            orientation: Horizontal,
                                        ],
                                    ],
                                ],
                                graph![
                                    data: slot_2_data,
                                    width: Fill,
                                    height: Fill,
                                    max: 100.0,
                                    color: gpu_color.clone(),
                                    fill_color: gpu_color.clone(),
                                    fill_opacity: 0.05,
                                    bg_color: hex("#000000",1.0),
                                    bg_opacity: 1.0,
                                    line_width: 2.0,
                                ],
                            ],
                        ],
                        column![
                            scrollable: false,
                            width: Fill,
                            height: Fill,
                            padding: none(),
                            children![
                                row![
                                    padding: all(Custom(5.0)),
                                    children![
                                        text![
                                            content: Self::key_label(slot_3_key),
                                        ],
                                        spacer![
                                            size: Fill,
                                            orientation: Horizontal,
                                        ],
                                    ],
                                ],
                                graph![
                                    data: slot_3_data,
                                    width: Fill,
                                    height: Fill,
                                    max: 100.0,
                                    color: gpu_color.clone(),
                                    fill_color: gpu_color.clone(),
                                    fill_opacity: 0.05,
                                    bg_color: hex("#000000",1.0),
                                    bg_opacity: 1.0,
                                    line_width: 2.0,
                                ],
                            ],
                        ],
                    ],
                ],
                column![
                    scrollable: false,
                    width: Fill,
                    height: Shrink,
                    padding: none(),
                    children: memory_graphs,
                ],
                // Stats
                row![
                    width: Fill,
                    padding: none(),
                    children![
                        stat_cell![
                            title: "Utilisation",
                            value: format!("{:.0}%", utilization),
                        ],
                        stat_cell![
                            title: "Power draw",
                            value: format!("{:.0} W", power_draw),
                        ],
                        stat_cell![
                            title: "GPU memory",
                            value: format!("{:.1} GB",memory_used),
                        ],
                        stat_cell![
                            title: "Temperature",
                            value: format!("{:.0} °C",temperature),
                        ],
                    ],
                ],
            ],
        ]
    }


}