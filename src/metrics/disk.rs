use sysinfo::Disks;

pub(crate) fn get_read(disks: &Disks, index: usize) -> Option<f32> {
    disks.iter().nth(index).map(|d| {
        d.usage().read_bytes as f32 / 1_048_576.0
    })
}

pub(crate) fn get_write(disks: &Disks, index: usize) -> Option<f32> {
    disks.iter().nth(index).map(|d| {
        d.usage().written_bytes as f32 / 1_048_576.0
    })
}