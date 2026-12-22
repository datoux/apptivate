mod apps;
mod config;
mod hotkeys;

use apps::App;
use config::Config;
use objc2::MainThreadMarker;
use objc2_app_kit::{NSApplication, NSApplicationActivationPolicy};
use std::path::PathBuf;
use std::process::ExitCode;

const USAGE: &str = "usage: aptivate [--check] [--config PATH]

  --check        validate the config and exit
  --config PATH  use PATH instead of ~/.config/aptivate/config.toml";

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("aptivate: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let mut check_only = false;
    let mut config_path = None;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--check" => check_only = true,
            "--config" => {
                config_path = Some(PathBuf::from(args.next().ok_or("--config needs a path")?))
            }
            "-h" | "--help" => {
                println!("{USAGE}");
                return Ok(());
            }
            other => return Err(format!("unknown argument \"{other}\"\n{USAGE}")),
        }
    }
    let config_path = match config_path {
        Some(path) => path,
        None => std::env::home_dir()
            .ok_or("cannot find the home directory")?
            .join(".config/aptivate/config.toml"),
    };

    let in_config = |e: String| format!("{}: {e}", config_path.display());
    let text = std::fs::read_to_string(&config_path).map_err(|e| in_config(e.to_string()))?;
    let config = Config::parse(&text).map_err(in_config)?;

    // A missing app only disables its own shortcut, so uninstalling one app
    // does not break the rest.
    let mut apps = Vec::new();
    let mut problems = 0;
    for binding in &config.bindings {
        match App::find(&binding.app) {
            Ok(app) => {
                if check_only {
                    println!("{} -> {}", binding.key, app.path().display());
                }
                apps.push((binding, app));
            }
            Err(error) => {
                eprintln!("aptivate: {}: {error}", binding.key);
                problems += 1;
            }
        }
    }
    if check_only {
        return match problems {
            0 => Ok(()),
            n => Err(format!("{n} problem(s) found")),
        };
    }

    let mtm = MainThreadMarker::new().expect("main runs on the main thread");
    let application = NSApplication::sharedApplication(mtm);
    // No Dock icon and no menu bar.
    application.setActivationPolicy(NSApplicationActivationPolicy::Accessory);

    let mut registered = 0;
    for (id, (binding, _)) in apps.iter().enumerate() {
        match hotkeys::register(id as u32, binding.key_code, config.modifiers) {
            Ok(()) => registered += 1,
            Err(error) => eprintln!("aptivate: {}: {error}", binding.key),
        }
    }
    if registered == 0 {
        return Err("no shortcuts could be registered".into());
    }

    let apps: Vec<App> = apps.into_iter().map(|(_, app)| app).collect();
    let hide_if_active = config.hide_if_active;
    hotkeys::on_press(move |id| {
        if let Some(app) = apps.get(id as usize) {
            app.toggle(hide_if_active);
        }
    })?;

    eprintln!("aptivate: {registered} shortcut(s) active");
    application.run();
    Ok(())
}
