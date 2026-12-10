use std::{fs, path::Path};

#[derive(Debug, Default)]
pub struct GraphicsDevice {
    pub pci_address: String,
    pub vendor_id: Option<String>,
    pub device_id: Option<String>,
    pub driver: Option<String>,
}

pub fn graphics_devices() -> Vec<GraphicsDevice> {
    let root = Path::new("/sys/bus/pci/devices");
    let Ok(entries) = fs::read_dir(root) else { return Vec::new() };
    let mut devices = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if !read_trimmed(path.join("class")).is_some_and(|value| value.starts_with("0x03")) { continue; }
        let driver = fs::read_link(path.join("driver")).ok()
            .and_then(|target| target.file_name().map(|name| name.to_string_lossy().into_owned()));
        devices.push(GraphicsDevice {
            pci_address: entry.file_name().to_string_lossy().into_owned(),
            vendor_id: read_trimmed(path.join("vendor")),
            device_id: read_trimmed(path.join("device")),
            driver,
        });
    }
    devices.sort_by(|a, b| a.pci_address.cmp(&b.pci_address));
    devices
}

fn read_trimmed(path: impl AsRef<Path>) -> Option<String> {
    fs::read_to_string(path).ok().map(|value| value.trim().to_string()).filter(|value| !value.is_empty())
}
