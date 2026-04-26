use kairos::*;
use crate:: Page;
use kairos::column;
use crate::components::nav_button::NavButton;

#[component]
pub struct Sidebar{
    active_page: Signal<Page>,
    collapsed: Signal<bool>,
}

impl Component for Sidebar {
    fn build(&self, _palette: &Palette) -> Widget {

        let collapsed = self.collapsed.get();
        let toggle = self.collapsed.clone();

        column![
            padding: Padding::none(),
            height: Fill,
            scrollable: false,
            width:if collapsed { Custom(56.0) } else { Custom(160.0) },
            background: hex("#000015",1.0),
            children![
                button![
                    label: icon![
                        source: Path(File("../assets/menu.svg")),
                        size: Md,
                    ],
                    width: Fill,
                    height: Custom(48.0),
                    padding: horizontal(Symmetrical(Custom(16.0))),
                    on_press: toggle.set(!collapsed),
                    style![
                        background: hex("#000015", 1.0),
                    ],
                ],
                nav_button![
                    label: "Performance",
                    page: Page::Performance,
                    signal: self.active_page,
                    collapsed: self.collapsed,
                    icon: icon![
                        source: Path(File("../assets/performance.svg")),
                        size: Md,
                    ],
                ],
                nav_button![
                    label: "Processes",
                    page: Page::Processes,
                    signal: self.active_page,
                    collapsed: self.collapsed,
                    icon: icon![
                        source: Path(File("../assets/processes.svg")),
                        size: Md,
                    ],
                ],
                nav_button![
                    label: "Services",
                    page: Page::Services,
                    signal: self.active_page,
                    collapsed: self.collapsed,
                    icon: icon![
                        source: Path(File("../assets/services.svg")),
                        size: Md,
                    ],
                ],
                nav_button![
                    label: "Startup Apps",
                    page: Page::Startup,
                    signal: self.active_page,
                    collapsed: self.collapsed,
                    icon: icon![
                        source: Path(File("../assets/startup.svg")),
                        size: Md,
                    ],
                ],
                nav_button![
                    label: "Networking",
                    page: Page::Network,
                    signal: self.active_page,
                    collapsed: self.collapsed,
                    icon: icon![
                        source: Path(File("../assets/networking.svg")),
                        size: Md,
                    ],
                ],
                spacer![
                    size: Fill,
                    orientation: Vertical,
                ],
                nav_button![
                    label: "Settings",
                    page: Page::Settings,
                    signal: self.active_page,
                    collapsed: self.collapsed,
                    icon: icon![
                        source: Path(File("../assets/settings.svg")),
                        size: Md,
                    ],
                ],
            ],

        ]
    }
}

impl Sidebar {
    pub fn new()  -> Sidebar {
        Sidebar{
            active_page: Signal::new(Page::Performance),
            collapsed: Signal::new(false),
        }
    }
}