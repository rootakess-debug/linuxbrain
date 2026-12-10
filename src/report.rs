use crate::diagnostics::Snapshot;

pub fn to_text(snapshot: &Snapshot) -> String {
    let mut out = String::from("Linux Brain — System Diagnostic Report\n======================================\n\n");
    out.push_str("SYSTEM\n------\n");
    push_field(&mut out, "Distribution", snapshot.distribution.as_deref());
    push_field(&mut out, "Hostname", snapshot.hostname.as_deref());
    push_field(&mut out, "Kernel", snapshot.kernel.as_deref());
    push_field(&mut out, "Architecture", Some(&snapshot.architecture));
    let uptime = snapshot.uptime_seconds.map(format_uptime);
    push_field(&mut out, "Uptime", uptime.as_deref());

    out.push_str("\nCPU\n---\n");
    if let Some(cpu) = &snapshot.cpu {
        push_field(&mut out, "Model", cpu.model.as_deref());
        out.push_str(&format!("Logical processors: {}\n", cpu.logical_processors));
        if let Some(load) = cpu.load_average {
            out.push_str(&format!("Load average (1/5/15 min): {:.2} / {:.2} / {:.2}\n", load[0], load[1], load[2]));
        }
    } else { out.push_str("CPU information unavailable.\n"); }

    out.push_str("\nMEMORY\n------\n");
    if let Some(memory) = &snapshot.memory {
        push_kib(&mut out, "Total RAM", memory.total_kib);
        push_kib(&mut out, "Available RAM", memory.available_kib);
        push_kib(&mut out, "Used RAM (estimated)", memory.used_kib);
        push_kib(&mut out, "Total swap", memory.swap_total_kib);
        push_kib(&mut out, "Free swap", memory.swap_free_kib);
    } else { out.push_str("Memory information unavailable.\n"); }

    out.push_str("\nFILESYSTEMS\n-----------\n");
    if snapshot.filesystems.is_empty() { out.push_str("Filesystem usage unavailable (df may be missing or restricted).\n"); }
    for fs in &snapshot.filesystems {
        out.push_str(&format!("{} on {} ({}) — total {}, used {}, available {}, usage {}\n",
            fs.device, fs.mount_point, fs.filesystem_type.as_deref().unwrap_or("unknown"),
            format_bytes(fs.total_bytes), format_bytes(fs.used_bytes), format_bytes(fs.available_bytes),
            fs.usage_percent.map(|v| format!("{v}%")).unwrap_or_else(|| "unknown".into())));
    }

    out.push_str("\nNETWORK INTERFACES\n------------------\n");
    if snapshot.network_interfaces.is_empty() { out.push_str("Network interface information unavailable.\n"); }
    for interface in &snapshot.network_interfaces {
        out.push_str(&format!("{}: state={}, mtu={}, mac={}, RX={}, TX={}\n",
            interface.name, interface.state.as_deref().unwrap_or("unknown"),
            interface.mtu.map(|v| v.to_string()).unwrap_or_else(|| "unknown".into()),
            interface.mac_address.as_deref().unwrap_or("unknown"),
            format_bytes(interface.received_bytes), format_bytes(interface.transmitted_bytes)));
    }

    out.push_str("\nSERVICES\n--------\n");
    push_field(&mut out, "Service manager", snapshot.service_manager.as_deref());
    if snapshot.running_services.is_empty() {
        out.push_str("Running service list unavailable or not supported by the detected service manager.\n");
    } else {
        for service in &snapshot.running_services { out.push_str(&format!("  - {service}\n")); }
    }

    out.push_str("\nGRAPHICS DEVICES\n----------------\n");
    if snapshot.graphics_devices.is_empty() { out.push_str("No PCI graphics devices detected, or sysfs is unavailable.\n"); }
    for device in &snapshot.graphics_devices {
        out.push_str(&format!("{} vendor={} device={} driver={}\n", device.pci_address,
            device.vendor_id.as_deref().unwrap_or("unknown"), device.device_id.as_deref().unwrap_or("unknown"),
            device.driver.as_deref().unwrap_or("unbound")));
    }

    out.push_str("\nNOTES\n-----\n");
    for note in &snapshot.notes { out.push_str(&format!("- {note}\n")); }
    out
}

pub fn to_json(snapshot: &Snapshot) -> String {
    let mut out = String::from("{\n");
    field(&mut out, "distribution", optional_string(snapshot.distribution.as_deref()), true);
    field(&mut out, "hostname", optional_string(snapshot.hostname.as_deref()), true);
    field(&mut out, "kernel", optional_string(snapshot.kernel.as_deref()), true);
    field(&mut out, "architecture", json_string(&snapshot.architecture), true);
    field(&mut out, "uptime_seconds", optional_number(snapshot.uptime_seconds), true);

    out.push_str("  \"cpu\": ");
    if let Some(cpu) = &snapshot.cpu {
        out.push_str(&format!("{{\"model\": {}, \"logical_processors\": {}, \"load_average\": {}}}",
            optional_string(cpu.model.as_deref()), cpu.logical_processors,
            cpu.load_average.map(|v| format!("[{:.3}, {:.3}, {:.3}]", v[0], v[1], v[2])).unwrap_or_else(|| "null".into())));
    } else { out.push_str("null"); }
    out.push_str(",\n  \"memory\": ");
    if let Some(memory) = &snapshot.memory {
        out.push_str(&format!("{{\"total_kib\": {}, \"available_kib\": {}, \"used_kib\": {}, \"swap_total_kib\": {}, \"swap_free_kib\": {}}}",
            optional_number(memory.total_kib), optional_number(memory.available_kib), optional_number(memory.used_kib),
            optional_number(memory.swap_total_kib), optional_number(memory.swap_free_kib)));
    } else { out.push_str("null"); }
    out.push_str(",\n  \"filesystems\": [");
    for (index, fs) in snapshot.filesystems.iter().enumerate() {
        if index > 0 { out.push(','); }
        out.push_str(&format!("\n    {{\"device\": {}, \"filesystem_type\": {}, \"total_bytes\": {}, \"used_bytes\": {}, \"available_bytes\": {}, \"usage_percent\": {}, \"mount_point\": {}}}",
            json_string(&fs.device), optional_string(fs.filesystem_type.as_deref()), optional_number(fs.total_bytes),
            optional_number(fs.used_bytes), optional_number(fs.available_bytes), optional_number(fs.usage_percent.map(u64::from)), json_string(&fs.mount_point)));
    }
    if !snapshot.filesystems.is_empty() { out.push('\n'); }
    out.push_str("  ],\n  \"network_interfaces\": [");
    for (index, interface) in snapshot.network_interfaces.iter().enumerate() {
        if index > 0 { out.push(','); }
        out.push_str(&format!("\n    {{\"name\": {}, \"state\": {}, \"mac_address\": {}, \"mtu\": {}, \"received_bytes\": {}, \"transmitted_bytes\": {}}}",
            json_string(&interface.name), optional_string(interface.state.as_deref()), optional_string(interface.mac_address.as_deref()),
            optional_number(interface.mtu), optional_number(interface.received_bytes), optional_number(interface.transmitted_bytes)));
    }
    if !snapshot.network_interfaces.is_empty() { out.push('\n'); }
    out.push_str("  ],\n");
    field(&mut out, "service_manager", optional_string(snapshot.service_manager.as_deref()), true);
    out.push_str("  \"running_services\": [");
    for (index, service) in snapshot.running_services.iter().enumerate() {
        if index > 0 { out.push_str(", "); }
        out.push_str(&json_string(service));
    }
    out.push_str("],\n  \"graphics_devices\": [");
    for (index, device) in snapshot.graphics_devices.iter().enumerate() {
        if index > 0 { out.push(','); }
        out.push_str(&format!("\n    {{\"pci_address\": {}, \"vendor_id\": {}, \"device_id\": {}, \"driver\": {}}}",
            json_string(&device.pci_address), optional_string(device.vendor_id.as_deref()),
            optional_string(device.device_id.as_deref()), optional_string(device.driver.as_deref())));
    }
    if !snapshot.graphics_devices.is_empty() { out.push('\n'); }
    out.push_str("  ],\n  \"notes\": [");
    for (index, note) in snapshot.notes.iter().enumerate() {
        if index > 0 { out.push_str(", "); }
        out.push_str(&json_string(note));
    }
    out.push_str("]\n}\n");
    out
}

fn field(out: &mut String, name: &str, value: String, comma: bool) {
    out.push_str(&format!("  {}: {}{}\n", json_string(name), value, if comma { "," } else { "" }));
}
fn push_field(out: &mut String, label: &str, value: Option<&str>) {
    out.push_str(&format!("{label}: {}\n", value.unwrap_or("Unavailable")));
}
fn push_kib(out: &mut String, label: &str, value: Option<u64>) {
    out.push_str(&format!("{label}: {}\n", value.map(|v| format!("{} MiB", v / 1024)).unwrap_or_else(|| "Unavailable".into())));
}
fn format_uptime(seconds: u64) -> String {
    let days = seconds / 86_400;
    let hours = (seconds % 86_400) / 3_600;
    let minutes = (seconds % 3_600) / 60;
    format!("{days}d {hours}h {minutes}m")
}
fn format_bytes(value: Option<u64>) -> String {
    value.map(|bytes| {
        const UNITS: [&str; 4] = ["B", "KiB", "MiB", "GiB"];
        let mut amount = bytes as f64;
        let mut unit = 0usize;
        while amount >= 1024.0 && unit < UNITS.len() - 1 { amount /= 1024.0; unit += 1; }
        format!("{amount:.1} {}", UNITS[unit])
    }).unwrap_or_else(|| "unknown".into())
}
fn optional_number(value: Option<u64>) -> String { value.map(|v| v.to_string()).unwrap_or_else(|| "null".into()) }
fn optional_string(value: Option<&str>) -> String { value.map(json_string).unwrap_or_else(|| "null".into()) }
fn json_string(value: &str) -> String {
    let mut out = String::from("\"");
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""), '\\' => out.push_str("\\\\"), '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"), '\t' => out.push_str("\\t"),
            c if c.is_control() => out.push_str(&format!("\\u{:04x}", c as u32)), c => out.push(c),
        }
    }
    out.push('"'); out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diagnostics::Snapshot;

    #[test]
    fn json_escapes_special_characters() { assert_eq!(json_string("a\"b\\c\n"), "\"a\\\"b\\\\c\\n\""); }
    #[test]
    fn report_handles_missing_values() {
        let report = to_text(&Snapshot::default());
        assert!(report.contains("Distribution: Unavailable"));
        assert!(report.contains("FILESYSTEMS"));
        assert!(report.contains("NETWORK INTERFACES"));
    }
    #[test]
    fn json_report_has_valid_outer_structure() {
        let report = to_json(&Snapshot::default());
        assert!(report.starts_with("{\n"));
        assert!(report.ends_with("}\n"));
        assert!(report.contains("\"network_interfaces\""));
    }
}
