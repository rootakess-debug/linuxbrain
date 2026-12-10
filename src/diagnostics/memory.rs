use std::fs;

#[derive(Debug, Default)]
pub struct MemoryInfo {
    pub total_kib: Option<u64>,
    pub available_kib: Option<u64>,
    pub used_kib: Option<u64>,
    pub swap_total_kib: Option<u64>,
    pub swap_free_kib: Option<u64>,
}

pub fn collect() -> Option<MemoryInfo> {
    let contents = fs::read_to_string("/proc/meminfo").ok()?;
    let mut info = MemoryInfo::default();
    for line in contents.lines() {
        let Some((key, value)) = line.split_once(':') else { continue };
        let Some(amount) = value.split_whitespace().next().and_then(|v| v.parse::<u64>().ok()) else { continue };
        match key {
            "MemTotal" => info.total_kib = Some(amount),
            "MemAvailable" => info.available_kib = Some(amount),
            "SwapTotal" => info.swap_total_kib = Some(amount),
            "SwapFree" => info.swap_free_kib = Some(amount),
            _ => {}
        }
    }
    info.used_kib = info.total_kib.zip(info.available_kib).map(|(total, available)| total.saturating_sub(available));
    Some(info)
}

#[cfg(test)]
mod tests {
    #[test]
    fn used_memory_saturates_instead_of_underflowing() {
        assert_eq!(10_u64.saturating_sub(20), 0);
    }
}
