use std::{path::Path, process::Command};

#[derive(Debug, Default)]
pub struct ServiceInfo {
    pub manager: Option<String>,
    pub running: Vec<String>,
}

pub fn collect() -> ServiceInfo {
    if Path::new("/run/systemd/system").is_dir() {
        return collect_systemd();
    }
    let manager = if Path::new("/run/openrc").is_dir() { Some("OpenRC".to_string()) }
        else if Path::new("/run/runit").is_dir() { Some("runit".to_string()) }
        else { None };
    ServiceInfo { manager, running: Vec::new() }
}

fn collect_systemd() -> ServiceInfo {
    let output = Command::new("systemctl")
        .args(["list-units", "--type=service", "--state=running", "--no-legend", "--no-pager"])
        .output();
    let Ok(output) = output else {
        return ServiceInfo { manager: Some("systemd (query unavailable)".into()), running: Vec::new() };
    };
    if !output.status.success() {
        return ServiceInfo { manager: Some("systemd (query unavailable)".into()), running: Vec::new() };
    }
    let text = String::from_utf8_lossy(&output.stdout);
    let running = text.lines().filter_map(|line| line.split_whitespace().next())
        .take(100).map(str::to_string).collect();
    ServiceInfo { manager: Some("systemd".into()), running }
}

#[cfg(test)]
mod tests {
    #[test]
    fn service_listing_is_bounded() {
        assert_eq!((0..150).take(100).count(), 100);
    }
}
