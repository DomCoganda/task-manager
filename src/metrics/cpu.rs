
pub(crate) fn get_usage(system: &sysinfo::System) -> Option<f32> {
    let sum = system.cpus()  // get the slice
        .iter()              // iterate over it
        .map( |cpu| cpu.cpu_usage())
        .sum::<f32>();       // sum all the f32 values

    let count = system.cpus().len() as f32;
    
    Some(sum / count)
}

pub(crate) fn get_current(system: &sysinfo::System, index:usize) -> Option<f32> {
    system.cpus().get(index).map(|cpu| cpu.cpu_usage())
}