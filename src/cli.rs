use std::{io, path::PathBuf};

pub const HELP: &str = "Linux Brain — local Linux diagnostics\n\nUSAGE:\n    linux-brain [OPTIONS]\n\nOPTIONS:\n    -h, --help          Show this help\n    -V, --version       Show version\n        --json          Print the report as JSON\n    -o, --output PATH   Save the report to PATH\n\nSAFETY:\n    This version performs read-only local inspection. It does not install\n    packages, load kernel modules, change boot settings, or repair filesystems.\n\nCOLLECTED INFORMATION:\n    Distribution, kernel, CPU, memory, filesystems, network interfaces,\n    service manager, running systemd services, and PCI graphics devices.\n";

#[derive(Debug, Default)]
pub struct Options { pub help: bool, pub version: bool, pub json: bool, pub output: Option<PathBuf> }

pub fn parse<I>(args: I) -> Result<Options, io::Error>
where I: IntoIterator<Item = String> {
    let mut options = Options::default();
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => options.help = true,
            "-V" | "--version" => options.version = true,
            "--json" => options.json = true,
            "-o" | "--output" => {
                let value = args.next().ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "--output requires a path"))?;
                if value.starts_with('-') { return Err(io::Error::new(io::ErrorKind::InvalidInput, "--output requires a path, not an option")); }
                options.output = Some(PathBuf::from(value));
            }
            _ => return Err(io::Error::new(io::ErrorKind::InvalidInput, format!("unknown option: {arg}\nTry --help for usage."))),
        }
    }
    Ok(options)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn parses_json_and_output() {
        let parsed = parse(vec!["--json".into(), "-o".into(), "report.json".into()]).unwrap();
        assert!(parsed.json); assert_eq!(parsed.output, Some(PathBuf::from("report.json")));
    }
    #[test] fn rejects_missing_output_path() { assert!(parse(vec!["--output".into()]).is_err()); }
    #[test] fn rejects_unknown_options() { assert!(parse(vec!["--unsafe-fix".into()]).is_err()); }
}
