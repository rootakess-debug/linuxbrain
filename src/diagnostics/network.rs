use std::{collections::HashMap, fs, path::Path};

#[derive(Debug, Default)]
pub struct NetworkInterface {
    pub name: String,
    pub state: Option<String>,
    pub mac_address: Option<String>,
    pub mtu: Option<u64>,
    pub received_bytes: Option<u64>,
    pub transmitted_bytes: Option<u64>,
}

pub fn collect() -> Vec<NetworkInterface> {
    let counters = read_counters();
    let root = Path::new("/sys/class/net");
    let Ok(entries) = fs::read_dir(root) else { return Vec::new() };
    let mut interfaces = Vec::new();

    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let path = entry.path();
        let (received_bytes, transmitted_bytes) = counters.get(&name).copied().unwrap_or((None, None));
        interfaces.push(NetworkInterface {
            name,
            state: read_value(path.join("operstate")),
            mac_address: read_value(path.join("address")),
            mtu: read_value(path.join("mtu")).and_then(|v| v.parse().ok()),
            received_bytes,
            transmitted_bytes,
        });
    }
    interfaces.sort_by(|a, b| a.name.cmp(&b.name));
    interfaces
}

fn read_value(path: impl AsRef<Path>) -> Option<String> {
    fs::read_to_string(path).ok().map(|v| v.trim().to_string()).filter(|v| !v.is_empty())
}

fn read_counters() -> HashMap<String, (Option<u64>, Option<u64>)> {
    let mut result = HashMap::new();
    let Ok(contents) = fs::read_to_string("/proc/net/dev") else { return result };
    for line in contents.lines().skip(2) {
        let Some((name, values)) = line.split_once(':') else { continue };
        let fields: Vec<&str> = values.split_whitespace().collect();
        if fields.len() < 9 { continue; }
        result.insert(name.trim().to_string(), (fields[0].parse().ok(), fields[8].parse().ok()));
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_receive_and_transmit_columns() {
        let fields: Vec<&str> = "100 0 0 0 0 0 0 0 200 0 0 0 0 0 0 0".split_whitespace().collect();
        assert_eq!(fields[0].parse::<u64>().unwrap(), 100);
        assert_eq!(fields[8].parse::<u64>().unwrap(), 200);
    }
}
