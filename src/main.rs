#![forbid(unsafe_code)]

//! SigmaOS-noctalia — SigmaOS/Hyprland-style desktop config tool.
//!
//! Commands:
//!   parse <file>     — parse a config file and print the canonical render
//!   validate <file>  — check a config file parses cleanly
//!   stats <file>     — count monitors, keybinds and exec-once entries
//!   render           — emit an empty config's render (sanity check)

use std::path::Path;
use std::process::ExitCode;

use sigmaos_noctalia::DesktopConfig;

fn fail(msg: impl std::fmt::Display) -> ExitCode {
    eprintln!("sigmaos-noctalia: {msg}");
    ExitCode::FAILURE
}

const USAGE: &str = "usage: sigmaos-noctalia <command>\n\
         \n\
         commands:\n\
         \x20 parse <file>\n\
         \x20 validate <file>\n\
         \x20 stats <file>\n\
         \x20 render";

fn usage() -> ! {
    eprintln!("{USAGE}");
    std::process::exit(2);
}

fn help() -> ! {
    println!("{USAGE}");
    std::process::exit(0);
}

fn load(path: &str) -> Result<DesktopConfig, String> {
    let text = std::fs::read_to_string(Path::new(path)).map_err(|e| format!("{path}: {e}"))?;
    DesktopConfig::parse(&text).map_err(|e| format!("{path}: {e}"))
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        help();
    }
    let Some((cmd, rest)) = args.split_first() else {
        usage();
    };
    match cmd.as_str() {
        "parse" => {
            let Some(path) = rest.first() else {
                return fail("parse requires a file path");
            };
            match load(path) {
                Ok(c) => {
                    print!("{}", c.render());
                    ExitCode::SUCCESS
                }
                Err(e) => fail(e),
            }
        }
        "validate" => {
            let Some(path) = rest.first() else {
                return fail("validate requires a file path");
            };
            match load(path) {
                Ok(c) => {
                    println!(
                        "{path}: ok ({} monitors, {} binds, {} exec-once)",
                        c.monitor_count(),
                        c.bind_count(),
                        c.exec_count()
                    );
                    ExitCode::SUCCESS
                }
                Err(e) => fail(e),
            }
        }
        "stats" => {
            let Some(path) = rest.first() else {
                return fail("stats requires a file path");
            };
            match load(path) {
                Ok(c) => {
                    println!("monitors:   {}", c.monitor_count());
                    println!("keybinds:   {}", c.bind_count());
                    println!("exec-once:  {}", c.exec_count());
                    ExitCode::SUCCESS
                }
                Err(e) => fail(e),
            }
        }
        "render" => {
            print!("{}", DesktopConfig::new().render());
            ExitCode::SUCCESS
        }
        _ => usage(),
    }
}
