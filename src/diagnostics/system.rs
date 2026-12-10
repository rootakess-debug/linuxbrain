use std::fs;

pub fn distribution() -> Option<String> {
    let contents = fs::read_to_string("/etc/os-release").ok()?;
    contents.lines().find_map(|line| line.strip_prefix("PRETTY_NAME=").map(|value| unquote(value).to_string()))
}

pub fn kernel_release() -> Option<String> {
    fs::read_to_string("/proc/sys/kernel/osrelease").ok()
        .map(|value| value.trim().to_string()).filter(|value| !value.is_empty())
}

pub fn hostname() -> Option<String> {
    fs::read_to_string("/etc/hostname").ok().map(|value| value.trim().to_string()).filter(|value| !value.is_empty())
}

pub fn uptime_seconds() -> Option<u64> {
    let contents = fs::read_to_string("/proc/uptime").ok()?;
    let seconds = contents.split_whitespace().next()?.parse::<f64>().ok()?;
    if !seconds.is_finite() || seconds < 0.0 { return None; }
    Some(seconds.floor() as u64)
}

fn unquote(value: &str) -> &str {
    value.strip_prefix('"').and_then(|v| v.strip_suffix('"')).unwrap_or(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removes_os_release_quotes() { assert_eq!(unquote("\"Example Linux\""), "Example Linux"); }
    #[test]
    fn preserves_unquoted_values() { assert_eq!(unquote("Example"), "Example"); }
}
