#![allow(unused_macros)]
use kairos::{component, icon, text, spacer, avatar, row, Component, Palette, Widget};

#[component]
#[allow(dead_code)]
pub struct ProcessRowWidget {
    pub name: String,
    pub cpu: f32,
    pub memory_mb: f32,
    pub disk_bps: u64,
    pub network: String,
    pub status: String,
    pub show_arrow: bool,
    pub arrow_rotation: f32,
    pub avatar_name: String,
    pub indent: bool,
}


impl ProcessRowWidget {
    pub fn new(
        name: String,
        status: String,
        cpu: f32,
        memory_mb: f32,
        disk_bps: u64,
        network: String,
        show_arrow: bool,
        arrow_rotation: f32,
        avatar_name: String,
        indent: bool,
    ) -> Self {
        ProcessRowWidget {
            name,
            status,
            cpu,
            memory_mb,
            disk_bps,
            network,
            show_arrow,
            arrow_rotation,
            avatar_name,
            indent,
        }
    }

}

impl Component for ProcessRowWidget {
    fn build(&self, _p: &Palette) -> Widget {
        row![
            width: Fill,
            height: Shrink,
            padding: all(Sm),
            children![
                if self.indent {
                    icon![
                        source: Path(Embedded("../assets/indent.svg")),
                        size: Md,
                        rotation: 0.0,
                        color: Palette(Accent),
                    ]
                } else if self.show_arrow {
                    icon![
                        source: Path(Embedded("../assets/arrow.svg")),
                        size: Md,
                        rotation: self.arrow_rotation,
                        color: Palette(Accent),
                    ]
                } else {
                    spacer![
                        size: Custom(20.0),
                        orientation: Horizontal,
                    ]
                },
                if self.indent {
                    spacer![
                        size: Custom(0.0),
                        orientation: Horizontal,
                    ]

                } else{
                    avatar![
                        name: self.avatar_name.clone(),
                        size: Md,
                    ]
                },
                text![
                    content: self.name.clone(),
                    style: Body,
                ],
                spacer![
                    size: Fill,
                    orientation: Horizontal,
                ],
                text![
                    content: self.status.clone(),
                    style: Body,
                    width: Custom(80.0),
                ],
                text![
                    content: format!("{:.1}%",self.cpu),
                    style: Body,
                    width: Custom(80.0),
                ],
                text![
                    content: format!("{:.1} MB",self.memory_mb),
                    style: Body,
                    width: Custom(80.0),],
                text![
                    content: format!("{} B/s",self.disk_bps),
                    style: Body,
                    width: Custom(80.0),
                ],
                text![
                    content: self.network.clone(),
                    style: Body,
                    width: Custom(80.0),
                ],
            ],
        ]
    }
}