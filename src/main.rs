mod cli;
mod diagnostics;
mod report;

use std::process::ExitCode;

fn main() -> ExitCode {
    #[cfg(not(target_os = "linux"))]
    {
        eprintln!("Linux Brain supports Linux operating systems only.");
        return ExitCode::from(2);
    }

    #[cfg(target_os = "linux")]
    {
        match run() {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("linux-brain: {error}");
                ExitCode::FAILURE
            }
        }
    }
}

#[cfg(target_os = "linux")]
fn run() -> Result<(), Box<dyn std::error::Error>> {
    let options = cli::parse(std::env::args().skip(1))?;
    if options.help {
        print!("{}", cli::HELP);
        return Ok(());
    }
    if options.version {
        println!("linux-brain {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }

    let snapshot = diagnostics::collect();
    let output = if options.json {
        report::to_json(&snapshot)
    } else {
        report::to_text(&snapshot)
    };

    if let Some(path) = options.output {
        std::fs::write(&path, output.as_bytes())?;
        println!("Report written to {}", path.display());
    } else {
        print!("{output}");
    }
    Ok(())
}
