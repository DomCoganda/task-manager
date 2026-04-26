
#[allow(dead_code)]
#[derive(Hash, Eq, PartialEq, Clone, Copy)]
pub enum GpuMetricKey {
    Utilization,
    MemoryUsed,
    MemoryTotal,
    Temperature,
    PowerDraw,
    Engine3D,
    EngineCopy,
    EngineVideoDecode,
    EngineVideoEncode,
    EngineVideoProcessing,
    SharedMemoryUsed,
    SharedMemoryTotal,
}

#[allow(dead_code)]
#[derive(Hash, Eq, PartialEq, Clone, Copy)]
pub enum MetricKey {
    //Performance Specific Values
    CpuCore(usize),
    CpuAggregate,
    CpuName,
    GpuUsage(usize),
    CpuSpeed,
    CpuUptime,
    ProcessCount,
    //Memory Specific Values
    MemoryAvailable,
    MemoryUsed,
    MemoryTotal,
    MemoryFree,
    SwapUsed,
    SwapTotal,
    //Disk Specific Values
    DiskUsage(usize),
    DiskReadBytes(usize),
    DiskWriteBytes(usize),
    DiskActiveTime(usize),
    DiskResponseTime(usize),
    //Wifi Specific View
    WifiUsage(usize),
    WifiSendBytes,
    WifiReceiveBytes,
    ////Gpu Specific Values
    GpuMetric(usize, GpuMetricKey),
}