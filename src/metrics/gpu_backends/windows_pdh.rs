use crate::metrics::keys::GpuMetricKey;

pub type GpuEngineMap = std::collections::HashMap<String, std::collections::HashMap<GpuMetricKey, f32>>;

fn parse_engine_type(engtype: &str) -> Option<GpuMetricKey>{
    match engtype {
        "3D" => Some(GpuMetricKey::Engine3D),
        "Copy" => Some(GpuMetricKey::EngineCopy),
        "VideoDecode" => Some(GpuMetricKey::EngineVideoDecode),
        "VideoEncode" => Some(GpuMetricKey::EngineVideoEncode),
        "VideoProcessing" => Some(GpuMetricKey::EngineVideoProcessing),
        _ => None,
    }
}

fn parse_counter_name(name: &str) -> Option<(String, GpuMetricKey)>{
    let luid_start = name.find("luid_")?;
    let luid_end = name.find("_phys")?;
    let luid = name[luid_start..luid_end].to_string();
    let eng_start = name.rfind("engtype_")?;
    let key = parse_engine_type(&name[eng_start + "engtype_".len()..])? ;
    Some((luid, key))
}

#[cfg(target_os = "windows")]
static VENDOR_LUIDS: std::sync::OnceLock<(Vec<String>, Vec<String>)>
= std::sync::OnceLock::new();

#[cfg(target_os = "windows")]
pub fn get_vendor_luids() -> &'static (Vec<String>, Vec<String>) {
    VENDOR_LUIDS.get_or_init(|| discover_vendor_luids())
}

#[cfg(target_os = "windows")]
pub fn discover_vendor_luids() -> (Vec<String>, Vec<String>) {
    use windows::Win32::System::Performance::*;
    use windows::core::PCWSTR;
    unsafe {
        let mut query: isize = 0;
        if PdhOpenQueryW(PCWSTR::null(), 0, &mut query) != 0 { return (vec![], vec![]); }
        let counter_path: Vec<u16> = "\\GPU Engine(*)\\Utilization Percentage"
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();

        let mut counter: isize = 0;
        if PdhAddEnglishCounterW(query, PCWSTR(counter_path.as_ptr()), 0, &mut counter) != 0 { return (vec![], vec![]); }

        let _ = PdhCollectQueryData(query);
        std::thread::sleep(std::time::Duration::from_millis(500));
        let _ = PdhCollectQueryData(query);
        let mut buf_size: u32 = 0;
        let mut item_count: u32 = 0;
        let _ = PdhGetFormattedCounterArrayW(counter, PDH_FMT_DOUBLE, &mut buf_size, &mut item_count, None);
        if buf_size == 0 { return (vec![], vec![]); }
        let mut buf: Vec<u8> = vec![0u8; buf_size as usize];
        let items_ptr = buf.as_mut_ptr() as *mut PDH_FMT_COUNTERVALUE_ITEM_W;
        let result = PdhGetFormattedCounterArrayW(counter, PDH_FMT_DOUBLE, &mut buf_size, &mut item_count, Some(items_ptr));
        if result != 0 { return (vec![], vec![]); }
        let items = std::slice::from_raw_parts(items_ptr, item_count as usize);
        let mut nvidia_luids: std::collections::HashSet<String> = std::collections::HashSet::new();
        let mut all_luids: std::collections::HashSet<String> = std::collections::HashSet::new();

        for item in items {
            let name = item.szName.to_string().unwrap_or_default();
            let luid_start = match name.find("luid_") { Some(i) => i, None => continue };
            let luid_end = match name.find("_phys") { Some(i) => i, None => continue };
            let luid = name[luid_start..luid_end].to_string();
            all_luids.insert(luid.clone());
            if name.contains("engtype_OFA") || name.contains("engtype_VR") || name.contains("engtype_Security") {
                nvidia_luids.insert(luid);
            }
        }

        let nvidia: Vec<String> = nvidia_luids.iter().cloned().collect();
        let mut other: Vec<String> = all_luids.difference(&nvidia_luids).cloned().collect();
        other.sort();
        eprintln!("nvidia_luids: {:?}", nvidia);
        eprintln!("other_luids: {:?}", other);
        (nvidia,other )

    }
}

pub fn start_pdh_thread() -> std::sync::Arc<std::sync::Mutex<GpuEngineMap>> {
    let map = std::sync::Arc::new(std::sync::Mutex::new(GpuEngineMap::new()));
    let map_clone = std::sync::Arc::clone(&map);
    std::thread::spawn(move || {
        pdh_loop(map_clone);
    });
    map
}

#[cfg(target_os = "windows")]
fn pdh_loop(map: std::sync::Arc<std::sync::Mutex<GpuEngineMap>>) {
    use windows::Win32::System::Performance::*;
    use windows::core::PCWSTR;

    unsafe {
        let mut query: isize = 0;
        if PdhOpenQueryW(PCWSTR::null(), 0, &mut query) != 0 { return; }

        let counter_path: Vec<u16> = "\\GPU Engine(*)\\Utilization Percentage"
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();

        let mut counter: isize = 0;
        if PdhAddEnglishCounterW(query, PCWSTR(counter_path.as_ptr()), 0, &mut counter) != 0 { return; }

        let _ = PdhCollectQueryData(query);
        loop {
            std::thread::sleep(std::time::Duration::from_millis(500));
            let _ = PdhCollectQueryData(query);
            let mut buf_size: u32 = 0;
            let mut item_count: u32 = 0;
            let _ = PdhGetFormattedCounterArrayW(counter, PDH_FMT_DOUBLE, &mut buf_size, &mut item_count, None);
            if buf_size == 0 { continue; }
            let mut buf: Vec<u8> = vec![0u8; buf_size as usize];
            let items_ptr = buf.as_mut_ptr() as *mut PDH_FMT_COUNTERVALUE_ITEM_W;
            let result = PdhGetFormattedCounterArrayW(counter, PDH_FMT_DOUBLE, &mut buf_size, &mut item_count, Some(items_ptr));
            if result != 0 { continue; }
            let items = std::slice::from_raw_parts(items_ptr, item_count as usize);
            let mut new_map = GpuEngineMap::new();
            for item in items {
                let name = item.szName.to_string().unwrap_or_default();
                let Some((luid, key)) = parse_counter_name(&name) else { continue; };
                let value = item.FmtValue.Anonymous.doubleValue as f32;
                *new_map.entry(luid)
                    .or_insert_with(Default::default)
                    .entry(key)
                    .or_insert(0.0) += value;
            }
            if let Ok(mut locked) = map.lock() {
                *locked = new_map;
                for (_luid, _) in locked.iter() {
                    //eprintln!("PDH map key: {}", luid);
                }
            }
        }
    }
}

#[cfg(not(target_os = "windows"))]
fn pdh_loop(_map: std::sync::Arc<std::sync::Mutex<GpuEngineMap>>) {
    loop { std::thread::sleep(std::time::Duration::from_secs(1)); }
}