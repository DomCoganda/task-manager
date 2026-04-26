use kairos::{hex, SignalBuffer, Signal, Component, Palette, Widget};
use crate::metrics::platform_info::PlatformInfo;
use crate::components::stat_cell::StatCell;

use kairos::text;
use kairos::row;
use kairos::column;
use kairos::spacer;
use kairos::graph;

#[derive(Clone)]
pub struct DiskDetailPage {
    index: usize,
    read_history: SignalBuffer<f32>,
    write_history: SignalBuffer<f32>,
    read_speed: Signal<f32>,
    write_speed: Signal<f32>,
    platform_info: PlatformInfo,
}

impl DiskDetailPage {
    pub fn new(
        index: usize,
        read_history: SignalBuffer<f32>,
        write_history: SignalBuffer<f32>,
        read_speed: Signal<f32>,
        write_speed: Signal<f32>,
        platform_info: PlatformInfo,
    ) -> Self {
        DiskDetailPage {
            index,
            read_speed,
            read_history,
            write_history,
            write_speed,
            platform_info

        }
    }
}

impl Component for DiskDetailPage {
    fn build(&self, _palette: &Palette) -> Widget {
        if self.platform_info.disks.is_empty() {
            return text![content: "No disks found",];
        }

        let disk = &self.platform_info.disks[self.index];
        let disk_name = disk.name.clone();
        let disk_kind = disk.kind.clone();
        let disk_size = disk.size.clone();
        let _disk_path = disk.device_path.clone();
        let spec_string = format!("{} · {} · {}", disk_name, disk_kind, disk_size);
        let read_data = self.read_history.read();
        let write_data = self.write_history.read();
        let read_speed = self.read_speed.get();
        let write_speed = self.write_speed.get();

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
                            content: format!("Disk {}", self.index),
                            style: H2,
                        ],
                        spacer![
                            size: Fill,
                            orientation: Horizontal,
                        ],
                        text![
                            content: spec_string,
                            style: Label,
                        ],
                    ],
                ],
                row![
                    width: Fill,
                    padding: all(Custom(5.0)),
                    children![
                        text![
                            content: "read MB/s",
                        ],
                        spacer!
                        [size: Fill,
                            orientation: Horizontal,
                        ],
                        text![
                            content: format!("{:.0} MB/s",read_speed),
                            color: hex("#32CD32", 1.0),
                        ],
                    ],
                ],
                graph![
                    data: read_data,
                    width: Fill,
                    height: Custom(250.0),
                    color: hex("#32CD32", 1.0),
                    fill_color: hex("#32CD32", 1.0),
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
                            content: "write MB/s",
                        ],
                        spacer![
                            size: Fill,
                            orientation: Horizontal,
                        ],
                        text![
                            content: format!("{:.0} MB/s",write_speed),
                            color: hex("#00BFFF", 1.0),],
                    ],
                ],
                graph![
                    data: write_data,
                    width: Fill,
                    height: Custom(200.0),
                    color: hex("#00BFFF", 1.0),
                    fill_color: hex("#00BFFF", 1.0),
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
                            title: "Active time",
                            value: "-",
                        ],
                        stat_cell![
                            title: "Avg response",
                            value: "-",
                        ],
                        stat_cell![
                            title: "Read".to_string(),
                            value: format!("{:.0} MB/s", read_speed),
                        ],
                        stat_cell![
                            title: "Write".to_string(),
                            value: format!("{:.0} MB/s", write_speed),
                        ],
                    ],
                ],
            ],
        ]
    }
}