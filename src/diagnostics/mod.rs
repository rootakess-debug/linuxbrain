mod cpu;
mod gpu;
mod memory;
mod network;
mod services;
mod storage;
mod system;

#[derive(Debug, Default)]
pub struct Snapshot {
    pub distribution: Option<String>,
    pub kernel: Option<String>,
    pub architecture: String,
    pub hostname: Option<String>,
    pub uptime_seconds: Option<u64>,
    pub cpu: Option<cpu::CpuInfo>,
    pub memory: Option<memory::MemoryInfo>,
    pub filesystems: Vec<storage::Filesystem>,
    pub network_interfaces: Vec<network::NetworkInterface>,
    pub service_manager: Option<String>,
    pub running_services: Vec<String>,
    pub graphics_devices: Vec<gpu::GraphicsDevice>,
    pub notes: Vec<String>,
}

pub fn collect() -> Snapshot {
    let mut snapshot = Snapshot::default();
    snapshot.distribution = system::distribution();
    snapshot.kernel = system::kernel_release();
    snapshot.architecture = std::env::consts::ARCH.to_string();
    snapshot.hostname = system::hostname();
    snapshot.uptime_seconds = system::uptime_seconds();
    snapshot.cpu = cpu::collect();
    snapshot.memory = memory::collect();
    snapshot.filesystems = storage::collect();
    snapshot.network_interfaces = network::collect();
    let services = services::collect();
    snapshot.service_manager = services.manager;
    snapshot.running_services = services.running;
    snapshot.graphics_devices = gpu::graphics_devices();
    snapshot.notes.push("Read-only inspection; no system changes were made.".into());
    snapshot.notes.push("Some information may be unavailable because of permissions, kernel configuration, or missing optional system tools.".into());
    snapshot
}
