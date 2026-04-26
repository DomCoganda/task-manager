#![allow(unused_macros)]

use windows::Win32::UI::WindowsAndMessaging::GetWindowThreadProcessId;
use kairos::Signal;

#[derive(Clone, Copy, PartialEq)]
pub enum SortColumn {
    Name,
    Cpu,
    Memory,
    Disk,
    Network,
}

#[derive(Clone)]
pub struct ProcessGroup {
    pub name: String,
    pub pid: u32,
    pub cpu: f32,
    pub memory: u64,
    pub disk_read: u64,
    pub disk_write: u64,
    pub children: Vec<ProcessRow>,
    pub expanded: Signal<bool>,
    pub exe: Option<String>,
}

#[derive(Clone)]
#[allow(dead_code)]
pub struct ProcessRow {
    pub name: String,
    pub pid: u32,
    pub cpu: f32,
    pub memory: u64,
    pub disk_read: u64,
    pub disk_write: u64,
    pub exe: Option<String>,
    pub parent_pid: Option<u32>,
}

#[derive(Clone)]
#[allow(dead_code)]
pub struct ContextMenuState {
    pub mouse_x: f32,
    pub mouse_y: f32,
    pub pid: u32,
    pub pids: Vec<u32>,
    pub exe: Option<String>,
}



#[cfg(target_os = "windows")]
unsafe extern "system" fn enum_callback(
    hwnd: windows::Win32::Foundation::HWND,
    lparam: windows::Win32::Foundation::LPARAM,
) -> windows::Win32::Foundation::BOOL {
    use windows::Win32::UI::WindowsAndMessaging::IsWindowVisible;
    use windows::Win32::Foundation::BOOL;

    unsafe {
        if IsWindowVisible(hwnd).as_bool() {
            let mut pid: u32 = 0;
            GetWindowThreadProcessId(hwnd, Some(&mut pid));
            if pid != 0 {
                let pids = &*(lparam.0 as *const std::sync::Mutex<std::collections::HashSet<u32>>);
                if let Ok(mut set) = pids.lock() {
                    set.insert(pid);
                }
            }
        }
    }
    BOOL(1)
}

#[cfg(target_os = "windows")]
pub fn get_window_pids() -> std::collections::HashSet<u32> {
    use windows::Win32::UI::WindowsAndMessaging::EnumWindows;
    use windows::Win32::Foundation::LPARAM;

    let pids: std::sync::Mutex<std::collections::HashSet<u32>> =
        std::sync::Mutex::new(std::collections::HashSet::new());

    unsafe {
        let _ = EnumWindows(
            Some(enum_callback),
            LPARAM(&pids as *const _ as isize),
        );
    }

    pids.into_inner().unwrap()
}

#[cfg(not(target_os = "windows"))]
pub fn get_window_pids() -> std::collections::HashSet<u32> {
    std::collections::HashSet::new()
}



pub fn group_processes(processes: Vec<ProcessRow>) -> Vec<ProcessGroup> {
    let mut buckets: std::collections::HashMap<String, Vec<ProcessRow>> = std::collections::HashMap::new();
    for p in processes {
        buckets.entry(p.name.clone()).or_insert_with(Vec::new).push(p);
    }
    let groups: Vec<ProcessGroup> = buckets.into_iter().map(|(name, mut procs)| {
        procs.sort_by_key(|p| p.pid);
        let cpu: f32 = procs.iter().map(|p| p.cpu).sum();
        let memory: u64 = procs.iter().map(|p| p.memory).sum();
        let disk_read: u64 = procs.iter().map(|p| p.disk_read).sum();
        let disk_write: u64 = procs.iter().map(|p| p.disk_write).sum();
        let pid = procs[0].pid;
        let exe = procs[0].exe.clone();
        let children = if procs.len() > 1 { procs } else { vec![] };
        ProcessGroup {
            name,
            pid,
            cpu,
            memory,
            disk_read,
            disk_write,
            children,
            expanded: Signal::new(false),
            exe,
        }
    }).collect();

    groups
}