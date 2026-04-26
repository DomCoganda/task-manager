use crate::metrics::process::ContextMenuState;

use kairos::{clickable, column, component, hex, text, Component, Palette, Signal, Widget};

#[component]
pub struct ContextMenuWidget {
    pub state: ContextMenuState,
    pub on_dismiss: Signal<Option<ContextMenuState>>,
}

fn kill_process(pids: Vec<u32>) {
    use sysinfo::{System, Pid};
    let mut sys = System::new();
    sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
    for pid in pids {
        if let Some(process) = sys.process(Pid::from_u32(pid)) {
            let name = process.name().to_string_lossy().to_lowercase();

            #[cfg(target_os = "windows")]
            let protected = ["explorer.exe", "winlogon.exe", "csrss.exe", "lsass.exe",
                "smss.exe", "wininit.exe", "services.exe", "system",
                "svchost.exe", "dwm.exe", "fontdrvhost.exe", "sihost.exe",
                "taskhostw.exe", "ctfmon.exe", "spoolsv.exe", "msmpeng.exe"];

            #[cfg(target_os = "macos")]
            let protected = ["launchd", "kernel_task", "windowserver", "loginwindow",
                "finder", "dock", "systemuiserver", "coreaudiod",
                "configd", "notifyd", "diskarbitrationd", "securityd"];

            #[cfg(target_os = "linux")]
            let protected = ["systemd", "init", "kthreadd", "xorg", "wayland",
                "gnome-shell", "plasmashell", "xfwm4", "openbox",
                "pulseaudio", "pipewire", "dbus-daemon", "networkmanager",
                "sshd", "sudo", "login"];

            if protected.iter().any(|p| name.contains(p)) {
                continue;
            }
            process.kill();
        }
    }
}

fn open_file_location(exe: &str) {
    #[cfg(target_os = "windows")]
    {
        if exe.contains("WindowsApps") {
            if let Some(parent) = std::path::Path::new(exe).parent() {
                std::process::Command::new("explorer")
                    .arg(parent)
                    .spawn().ok();
            }
        } else {
            std::process::Command::new("explorer")
                .arg(format!("/select,{}", exe))
                .spawn().ok();
        }
    }

    #[cfg(target_os = "macos")]
    std::process::Command::new("open")
        .args(["-R", exe])
        .spawn().ok();

    #[cfg(target_os = "linux")]
    {
        let folder = std::path::Path::new(exe)
            .parent()
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_default();
        std::process::Command::new("xdg-open")
            .arg(folder)
            .spawn().ok();
    }
}

impl ContextMenuWidget {
    pub fn new() -> Self {
        ContextMenuWidget {
            state: ContextMenuState {
                mouse_x: 0.0,
                mouse_y: 0.0,
                pid: 0,
                exe: None,
                pids: vec![0],
            },
            on_dismiss: Signal::new(None),
        }
    }
}

impl Component for ContextMenuWidget {
    fn build(&self, _palette: &Palette) -> Widget {
        let exe = self.state.exe.clone();
        let dismiss1 = self.on_dismiss.clone();
        let dismiss2 = self.on_dismiss.clone();
        let dismiss3 = self.on_dismiss.clone();
        let pids = self.state.pids.clone();
        column![
            scrollable: false,
            width: Custom(200.0),
            height: Shrink,
            padding: all(Sm),
            background: hex("#1E3A5F", 1.0),
            children![
                clickable![
                    bindings: [
                        MouseButton(Left) => {
                            kill_process(pids.clone());
                            dismiss1.set(None);
                        },
                    ],
                    text![
                        content: "End Task",
                        style: Body,
                        color:Palette(Accent),
                    ]
                ],
                clickable![
                    bindings: [
                        MouseButton(Left) => {
                            if let Some(path) = &exe {
                                open_file_location(path);
                            }
                            dismiss2.set(None);
                        },
                    ],
                    text![
                        content: "Open File Location",
                        style: Body,
                    ]
                ],
                clickable![
                    bindings: [
                        MouseButton(Left) => {
                            dismiss3.set(None);
                        },
                    ],
                    text![
                        content: "Properties",
                        style: Body,
                    ]
                ],
            ],
        ]
    }
}