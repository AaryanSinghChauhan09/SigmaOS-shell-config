//! sigmaos-shell-config — SigmaOS shell configuration CLI
#![forbid(unsafe_code)]
//! Backed by `sigmaos_shell_config::ShellConfig`.
//! Config is TOML at `default_config_path()` (`shell.toml`).

use sigmaos_shell_config::{default_config_path, ShellConfig};
use std::env;
use std::path::PathBuf;
use std::process::exit;

fn usage() -> ! {
    eprintln!("usage: sigmaos-shell-config <command> [args]");
    eprintln!("commands:");
    eprintln!("  init                     write the default SigmaOS shell config");
    eprintln!("  show [file]              print config as TOML");
    eprintln!("  validate [file]          validate a config file");
    eprintln!("  module <name> <on|off>   enable/disable a bar module in the default config");
    eprintln!("  apply [dir]              apply config to a directory (default: user config dir)");
    eprintln!("  path                     show the default config path");
    exit(2);
}

fn resolve(path: Option<&String>) -> Result<PathBuf, String> {
    if let Some(p) = path {
        return Ok(PathBuf::from(p));
    }
    default_config_path().ok_or_else(|| "cannot determine default config path".to_string())
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }
    let result: Result<(), String> = (|| {
        match args[0].as_str() {
            "init" => {
                let cfg = ShellConfig::sigmaos_default();
                cfg.validate().map_err(|e| e.to_string())?;
                let path = resolve(args.get(1))?;
                if let Some(dir) = path.parent() {
                    std::fs::create_dir_all(dir)
                        .map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
                }
                std::fs::write(&path, cfg.to_toml().map_err(|e| e.to_string())?)
                    .map_err(|e| format!("cannot write {}: {e}", path.display()))?;
                println!("wrote {}", path.display());
            }
            "show" => {
                let path = resolve(args.get(1))?;
                let cfg = ShellConfig::load(&path).map_err(|e| e.to_string())?;
                print!("{}", cfg.to_toml().map_err(|e| e.to_string())?);
            }
            "validate" => {
                let path = resolve(args.get(1))?;
                ShellConfig::load(&path).map_err(|e| e.to_string())?;
                println!("valid");
            }
            "module" => {
                if args.len() != 3 {
                    return Err("usage: sigmaos-shell-config module <name> <on|off>".into());
                }
                let path = resolve(None)?;
                let mut cfg = ShellConfig::load(&path).map_err(|e| e.to_string())?;
                let enabled = match args[2].as_str() {
                    "on" => true,
                    "off" => false,
                    other => return Err(format!("invalid value '{other}'")),
                };
                cfg.set_module_enabled(&args[1], enabled)
                    .map_err(|e| e.to_string())?;
                cfg.apply(path.parent().unwrap_or(&path))
                    .map_err(|e| e.to_string())?;
                println!(
                    "module '{}' {}",
                    args[1],
                    if enabled { "enabled" } else { "disabled" }
                );
            }
            "apply" => {
                let src = resolve(None)?;
                let cfg = ShellConfig::load(&src).map_err(|e| e.to_string())?;
                let dir = match args.get(1) {
                    Some(d) => PathBuf::from(d),
                    None => sigmaos_shell_config::default_config_dir()
                        .ok_or_else(|| "cannot determine default config dir".to_string())?,
                };
                let out = cfg.apply(&dir).map_err(|e| e.to_string())?;
                println!("applied -> {}", out.display());
            }
            "path" => match default_config_path() {
                Some(p) => println!("{}", p.display()),
                None => println!("(no config path)"),
            },
            other => return Err(format!("unknown command: {other}")),
        }
        Ok(())
    })();
    match result {
        Ok(()) => {}
        Err(e) => {
            eprintln!("sigmaos-shell-config: {e}");
            if e.starts_with("unknown command") {
                usage();
            }
            exit(1);
        }
    }
}
