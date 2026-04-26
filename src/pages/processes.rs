#![allow(unused_macros)]

use crate::metrics::process::{ProcessRow, ProcessGroup, SortColumn, ContextMenuState};
use crate::components::processor_row::ProcessRowWidget;
use crate::components::context_menu::ContextMenuWidget;

use kairos::{Component, Palette, Widget, Signal, WidgetStyle, hex};
use kairos::BorderRadius::Rounded;
use kairos::spacer;
use kairos::text;
use kairos::row;
use kairos::divider;
use kairos::widget_style;
use kairos::border;
use kairos::column;
use kairos::positioned;
use kairos::stack;
use kairos::text_input;
use kairos::clickable;



#[derive(Clone)]
pub struct ProcessesInfo {
    pub processes: Signal<Vec<ProcessRow>>,
    pub apps_collapsed: Signal<bool>,
    pub bg_collapsed: Signal<bool>,
    pub sort_column: Signal<SortColumn>,
    pub sort_desc: Signal<bool>,
    pub groups: Signal<Vec<ProcessGroup>>,
    pub search: Signal<String>,
    pub context_menu: Signal<Option<ContextMenuState>>,
    pub sidebar_collapsed: Signal<bool>
}



#[allow(dead_code)]
#[derive(Clone)]
pub struct ProcessesPage {
    pub processes: Signal<Vec<ProcessRow>>,
    pub apps_collapsed: Signal<bool>,
    pub bg_collapsed: Signal<bool>,
    pub sort_column: Signal<SortColumn>,
    pub sort_desc: Signal<bool>,
    pub groups: Signal<Vec<ProcessGroup>>,
    pub search: Signal<String>,
    pub context_menu: Signal<Option<ContextMenuState>>,
    sidebar_collapsed: Signal<bool>
}

impl ProcessesPage {
    pub fn new(info: ProcessesInfo) -> Self {
        ProcessesPage {
            processes: info.processes,
            apps_collapsed: info.apps_collapsed,
            bg_collapsed: info.bg_collapsed,
            sort_column: info.sort_column,
            sort_desc: info.sort_desc,
            groups: info.groups,
            search: info.search,
            context_menu: info.context_menu,
            sidebar_collapsed: info.sidebar_collapsed,
        }
    }
}

impl Component for ProcessesPage {
    fn build(&self, _palette: &Palette) -> Widget {
        let grouped = self.groups.get_clone();
        let sort_col = self.sort_column.get();
        let desc = self.sort_desc.get();
        let sidebar_width = if self.sidebar_collapsed.get() { 36.0 } else { 140.0 };

        let is_system = |p: &ProcessGroup| {
            p.exe.as_deref()
                .map(|e| e.contains("\\Windows\\System32\\") || e.contains("\\Windows\\SysWOW64\\"))
                .unwrap_or(false)
        };

        let window_pids = crate::metrics::process::get_window_pids();
        let has_window = |p: &ProcessGroup| {
            window_pids.contains(&p.pid) ||
                p.children.iter().any(|c| window_pids.contains(&c.pid))
        };

        let query = self.search.get_clone().to_lowercase();

        let mut apps: Vec<ProcessGroup> = grouped.iter()
            .filter(|p| !is_system(p) && has_window(p))
            .cloned()
            .collect();
        apps.retain(|p| p.name.to_lowercase().contains(&query));

        let mut background: Vec<ProcessGroup> = grouped.iter()
            .filter(|p| !is_system(p) && !has_window(p))
            .cloned()
            .collect();
        background.retain(|p| p.name.to_lowercase().contains(&query));

        let sort_fn = |a: &ProcessGroup, b: &ProcessGroup| {
            let ord = match sort_col {
                SortColumn::Name => a.name.cmp(&b.name),
                SortColumn::Cpu => a.cpu.partial_cmp(&b.cpu).unwrap_or(std::cmp::Ordering::Equal),
                SortColumn::Memory => a.memory.cmp(&b.memory),
                SortColumn::Disk => (a.disk_read + a.disk_write).cmp(&(b.disk_read + b.disk_write)),
                SortColumn::Network => std::cmp::Ordering::Equal,
            };
            if desc { ord.reverse() } else { ord }
        };

        apps.sort_by(sort_fn);
        background.sort_by(sort_fn);

        let make_sort_handler = |col: SortColumn| {
            let sc = self.sort_column.clone();
            let sd = self.sort_desc.clone();
            move || {
                if sc.get() == col {
                    sd.set(!sd.get());
                } else {
                    sc.set(col);
                    sd.set(true);
                }
            }
        };


        let context_menu_sig = self.context_menu.clone();
        let build_group_rows = |p: &ProcessGroup| -> Widget {
            let mem_mb = p.memory as f32 / 1_048_576.0;
            let disk = p.disk_read + p.disk_write;
            let has_children = !p.children.is_empty();
            let expanded = p.expanded.clone();
            let expanded_val = p.expanded.get();
            let child_count = p.children.len();
            let pid = p.pid;

            let header = ProcessRowWidget::new(
                if has_children { format!("{} ({})", p.name, child_count) } else { p.name.clone() },
                "Running".to_string(),
                p.cpu,
                mem_mb,
                disk,
                "0 Mbps".to_string(),
                has_children,
                if expanded_val { 90.0 } else { 0.0 },
                p.name.clone(),
                false,
            ).build(_palette);

            let child_rows: Vec<Widget> = if expanded_val {

                p.children.iter().map(|c| {
                    let mem_mb = c.memory as f32 / 1_048_576.0;
                    let disk = c.disk_read + c.disk_write;
                    let child_exe = c.exe.clone();
                    let ctx = context_menu_sig.clone();
                    let group_pids: Vec<u32> = p.children.iter().map(|c| c.pid).collect();
                    let child_widget = ProcessRowWidget::new(
                        c.name.clone(),
                        "Running".to_string(),
                        c.cpu,
                        mem_mb,
                        disk,
                        "0 Mbps".to_string(),
                        false,
                        0.0,
                        c.name.clone(),
                        true,
                    ).build(_palette);
                    clickable![
                        bindings: [
                            MouseButton(Right) => (x, y) {
                                ctx.set(Some(ContextMenuState {
                                    mouse_x: x,
                                    mouse_y: y,
                                    pid,
                                    pids: group_pids.clone(),
                                    exe: child_exe.clone(),
                                }));
                            },
                        ],
                        child_widget
                    ]
                }).collect()
            } else {
                vec![]
            };

            if has_children {
                let group_pids: Vec<u32> = p.children.iter().map(|c| c.pid).collect();
                let ctx = context_menu_sig.clone();
                let child_exe = p.exe.clone();
                let mut rows = vec![
                    clickable![
                        bindings: [
                            MouseButton(Left) => {
                                expanded.set(!expanded.get());
                            },
                            MouseButton(Right) => (x, y) {
                                ctx.set(Some(ContextMenuState {
                                    mouse_x: x,
                                    mouse_y: y,
                                    pid,
                                    exe: child_exe.clone(),
                                    pids: group_pids.clone(),
                                }));
                            },
                        ],
                        column![
                            scrollable: false,
                            width: Fill,
                            height: Shrink,
                            padding: none(),
                            children: vec![header],
                        ]
                    ],
                ];
                for child in child_rows {
                    rows.push(child);
                }
                column![
                    scrollable: false,
                    width: Fill,
                    height: Shrink,
                    padding: none(),
                    children: rows,
                ]
            } else {
                let child_exe = p.exe.clone();
                let ctx = context_menu_sig.clone();
                column![
                    scrollable: false,
                    width: Fill,
                    height: Shrink,
                    padding: none(),
                    children: vec![
                        clickable![
                            bindings: [
                                MouseButton(Right) => (x, y) {
                                    ctx.set(Some(ContextMenuState {
                                        mouse_x: x,
                                        mouse_y: y,
                                        pid,
                                        exe: child_exe.clone(),
                                        pids: vec![pid],
                                    }));
                                },
                            ],
                            header
                        ]
                    ],
                ] 
            }
        };



        let context_menu_state = self.context_menu.get_clone();
        let context_menu_dismiss = self.context_menu.clone();
        let app_rows: Vec<Widget> = apps.iter().map(|p| build_group_rows(p)).collect();
        let bg_rows: Vec<Widget> = background.iter().map(|p| build_group_rows(p)).collect();

        let apps_collapsed_sig = self.apps_collapsed.clone();
        let bg_collapsed_sig = self.bg_collapsed.clone();
        let apps_collapsed = self.apps_collapsed.get();
        let bg_collapsed = self.bg_collapsed.get();

        let sort_name = make_sort_handler(SortColumn::Name);
        let sort_cpu = make_sort_handler(SortColumn::Cpu);
        let sort_memory = make_sort_handler(SortColumn::Memory);
        let sort_disk = make_sort_handler(SortColumn::Disk);
        let sort_network = make_sort_handler(SortColumn::Network);


        let context_menu_dismiss2 = context_menu_dismiss.clone();
        let (menu_x, menu_y, menu_widget) = if let Some(state) = context_menu_state {
            (
                state.mouse_x,
                state.mouse_y,
                context_menu_widget![
                    state: state.clone(),
                    on_dismiss: context_menu_dismiss2.clone(),
                ].build(_palette)
            )
        } else {
            (0.0, 0.0, spacer![
                size: Custom(0.0),
                orientation: Horizontal,
            ])
        };

        stack![
            offset: (sidebar_width, 0.0),
            positioned![
                x: menu_x,
                y: menu_y,
                width: Shrink,
                height: Shrink,
                child: Box::new(menu_widget),
            ],
            children![
                // bottom layer — full page
                column![
                    scrollable: false,
                    width: Fill,
                    height: Fill,
                    padding: none(),
                    background: Palette(Background),
                    children![
                        // fixed column headers
                        row![
                            width: Fill,
                            height: Shrink,
                            padding: all(Sm),
                            children![
                                spacer![
                                    size: Custom(60.0),
                                    orientation: Horizontal,
                                ],
                                text_input![
                                    value: self.search.clone(),
                                    width: Fill,
                                    placeholder: "Search processes...",
                                    style: widget_style![
                                        border: border![
                                            radius: Rounded(8.0),
                                        ],
                                    ],
                                ],
                                spacer![
                                    size: Custom(60.0),
                                    orientation: Horizontal,
                                ],
                            ],
                        ],
                        divider![],
                        row![
                            width: Fill,
                            height: Shrink,
                            padding: all(Sm),
                            children![
                                clickable![
                                    bindings: [
                                        MouseButton(Left) => {
                                            sort_name();
                                        }
                                    ],
                                    text![
                                        content: "Name",
                                        style: Label,
                                    ]
                                ],
                                spacer![
                                    size: Fill,
                                    orientation: Horizontal,
                                ],
                                clickable![
                                    bindings: [
                                        MouseButton(Left) => {
                                            sort_cpu();
                                        }
                                    ],
                                    text![
                                        content: "CPU",
                                        style: Label,
                                        width: Custom(80.0),
                                    ]
                                ],
                                clickable![
                                    bindings: [
                                        MouseButton(Left) => {
                                            sort_memory();
                                        }
                                    ],
                                    text![
                                        content: "Memory",
                                        style: Label,
                                        width: Custom(80.0),
                                    ]
                                ],
                                clickable![
                                    bindings: [
                                        MouseButton(Left) => {
                                            sort_disk();
                                        }
                                    ],
                                    text![
                                        content: "Disk",
                                        style: Label,
                                        width: Custom(80.0),
                                    ]
                                ],
                                clickable![
                                    bindings: [
                                        MouseButton(Left) => {
                                            sort_network();
                                        }
                                    ],
                                    text![
                                        content: "Network",
                                        style: Label,
                                        width: Custom(80.0),
                                    ]
                                ],
                            ],
                        ],
                        divider![],
                        // scrollable content
                        column![
                            scrollable: true,
                            width: Fill,
                            height: Fill,
                            padding: none(),
                            children![
                                clickable![
                                    bindings: [
                                        MouseButton(Left) => {
                                            apps_collapsed_sig.set(!apps_collapsed_sig.get());
                                        }
                                    ],
                                    row![
                                        width: Fill,
                                        height: Shrink,
                                        padding: all(Sm),
                                        background: hex("#050515", 1.0),
                                        children![
                                            text![
                                                content: format!("Apps ({})", apps.len()),
                                                style: Label,
                                            ],
                                        ],
                                    ]
                                ],
                                column![
                                    scrollable: false,
                                    width: Fill,
                                    height: Shrink,
                                    padding: none(),
                                    children: if apps_collapsed { vec![] } else { app_rows },
                                ],
                                clickable![
                                    bindings: [
                                        MouseButton(Left) => {
                                            bg_collapsed_sig.set(!bg_collapsed_sig.get());
                                        }
                                    ],
                                    row![
                                        width: Fill,
                                        height: Shrink,
                                        padding: all(Sm),
                                        background: hex("#050515", 1.0),
                                        children![
                                           text![
                                                content: format!("Background ({})", background.len()),
                                                style: Label,
                                            ]
                                        ],
                                    ]
                                ],

                                column![
                                    scrollable: false,
                                    width: Fill,
                                    height: Shrink,
                                    padding: none(),
                                    children: if bg_collapsed { vec![] } else { bg_rows },
                                ],
                            ],
                        ],
                    ],
                ],
            ],
        ]
    }
}