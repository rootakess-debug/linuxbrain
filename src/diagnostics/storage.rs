use std::process::Command;

#[derive(Debug, Default)]
pub struct Filesystem {
    pub device: String,
    pub filesystem_type: Option<String>,
    pub total_bytes: Option<u64>,
    pub used_bytes: Option<u64>,
    pub available_bytes: Option<u64>,
    pub usage_percent: Option<u8>,
    pub mount_point: String,
}

pub fn collect() -> Vec<Filesystem> {
    let output = Command::new("df").args(["-P", "-B1"]).output();
    let Ok(output) = output else { return Vec::new() };
    if !output.status.success() { return Vec::new(); }

    let text = String::from_utf8_lossy(&output.stdout);
    let mut filesystems = Vec::new();
    for line in text.lines().skip(1) {
        let columns: Vec<&str> = line.split_whitespace().collect();
        if columns.len() < 6 { continue; }
        let total = columns[1].parse::<u64>().ok();
        let used = columns[2].parse::<u64>().ok();
        let available = columns[3].parse::<u64>().ok();
        let percent = columns[4].trim_end_matches('%').parse::<u8>().ok();
        filesystems.push(Filesystem {
            device: columns[0].to_string(),
            filesystem_type: None,
            total_bytes: total,
            used_bytes: used,
            available_bytes: available,
            usage_percent: percent,
            mount_point: columns[5..].join(" ").replace("\\040", " "),
        });
    }
    filesystems
}

#[cfg(test)]
mod tests {
    #[test]
    fn parses_percentage_without_percent_sign() {
        assert_eq!("87%".trim_end_matches('%').parse::<u8>().unwrap(), 87);
    }
}
