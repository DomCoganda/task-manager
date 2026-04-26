pub(crate) fn get_used(system: &sysinfo::System) -> Option<f32> {
    let bytes: u64 = system.used_memory();
    let gb = (bytes / 1_073_741_824u64) as f32;
    Some(gb)
}
pub(crate) fn get_free(system: &sysinfo::System) -> Option<f32> {
    let bytes: u64 = system.free_memory();
    let gb = (bytes / 1_073_741_824u64) as f32;
    Some(gb)
}
pub(crate) fn get_available(system: &sysinfo::System) -> Option<f32> {
    let bytes: u64 = system.available_memory();
    let gb = (bytes / 1_073_741_824u64) as f32;
    Some(gb)
}

pub(crate) fn get_total(system: &sysinfo::System) -> Option<f32> {
    let bytes: u64 = system.total_memory();
    let gb = (bytes / 1_073_741_824u64) as f32;
    Some(gb)
}
pub(crate) fn get_swap_total(system: &sysinfo::System) -> Option<f32> {
    let bytes: u64 = system.total_swap();
    let gb = (bytes / 1_073_741_824u64) as f32;
    Some(gb)
}

pub(crate) fn get_swap_used(system: &sysinfo::System) -> Option<f32> {
    let bytes: u64 = system.used_swap();
    let gb = (bytes / 1_073_741_824u64) as f32;
    Some(gb)
}