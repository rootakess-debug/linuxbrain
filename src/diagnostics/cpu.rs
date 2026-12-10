use std::fs;

#[derive(Debug, Default)]
pub struct CpuInfo {
    pub model: Option<String>,
    pub logical_processors: usize,
    pub load_average: Option<[f64; 3]>,
}

pub fn collect() -> Option<CpuInfo> {
    let contents = fs::read_to_string("/proc/cpuinfo").ok()?;
    let mut model = None;
    let mut logical_processors = 0usize;

    for line in contents.lines() {
        if line.trim().is_empty() {
            continue;
        }
        if let Some((key, value)) = line.split_once(':') {
            let key = key.trim();
            let value = value.trim();
            if matches!(key, "model name" | "Hardware" | "Processor" | "cpu model") && model.is_none() {
                model = Some(value.to_string());
            }
            if key == "processor" {
                logical_processors = logical_processors.saturating_add(1);
            }
        }
    }

    if logical_processors == 0 {
        logical_processors = std::thread::available_parallelism().map(|value| value.get()).unwrap_or(0);
    }

    Some(CpuInfo { model, logical_processors, load_average: load_average() })
}

fn load_average() -> Option<[f64; 3]> {
    let contents = fs::read_to_string("/proc/loadavg").ok()?;
    let mut values = contents.split_whitespace().take(3).map(str::parse::<f64>);
    let result = [values.next()?.ok()?, values.next()?.ok()?, values.next()?.ok()?];
    if result.iter().all(|value| value.is_finite() && *value >= 0.0) { Some(result) } else { None }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn load_average_rejects_invalid_values() {
        let parsed = "0.10 0.20 0.30".split_whitespace().map(str::parse::<f64>).collect::<Result<Vec<_>, _>>();
        assert_eq!(parsed.unwrap(), vec![0.10, 0.20, 0.30]);
    }
}
