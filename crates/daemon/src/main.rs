#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use config_parser::Config;
use notify::{EventKind, RecursiveMode, Watcher};
use std::env;
use std::error::Error;
use std::path::{Path, PathBuf};
use std::sync::mpsc::channel;
use std::time::Duration;
use std::process::Command;

fn main() -> Result<(), Box<dyn Error>> {
    let config_path = Config::default_path()?;
    let target_exe = find_random_bg_exe()?;

    println!("Target executable: {}", &target_exe.display());

    sync_schedule(&config_path, &target_exe)?;

    Command::new(&target_exe).spawn()?;

    watch_config(&config_path, &target_exe)?;

    Ok(())
}

//Find the executable
fn find_random_bg_exe() -> Result<PathBuf, Box<dyn Error>> {
    let current_exe = env::current_exe()?;
    let exe_name = format!("random-bg{}", env::consts::EXE_SUFFIX); //".exe" on windows "" on linux or mac
    Ok(current_exe.with_file_name(exe_name))
}

fn sync_schedule(config_path: &Path, target_exe: &Path) -> Result<(), Box<dyn Error>> {
    let config = Config::load(config_path)?;
    wallpaper::set_mode(config.wallpaper_mode)?;
    scheduler::update_schedule(target_exe, config.interval_minutes)?;
    println!(
        "Schedule synced: running every {} minute(s).",
        config.interval_minutes
    );
    Ok(())
}

fn watch_config(config_path: &Path, target_exe: &Path) -> Result<(), Box<dyn Error>> {
    // Create a multi-producer, single-consumer (mpsc) channel to receive OS file events
    let (tx, rx) = channel();
    let mut watcher = notify::recommended_watcher(tx)?;

    let abs_config = config_path.canonicalize()?;
    let watch_dir = abs_config
        .parent()
        .ok_or("Could not find parent directory of config.toml")?;

    watcher.watch(watch_dir, RecursiveMode::NonRecursive)?;
    println!("Watching {} for changes...", abs_config.display());

    //Block and wait for events from the reciever (rx)
    for result in &rx {
        match result {
            Ok(event) => {
                let touches_config = event.paths.iter().any(|p| p == &abs_config); //Path is the config file
                let is_write = matches!(event.kind, EventKind::Modify(_) | EventKind::Create(_)); //Is a write operation

                if touches_config && is_write {
                    //Give the text editor time to finish writing
                    std::thread::sleep(Duration::from_millis(150));

                    //Drain any duplicate events
                    while rx.try_recv().is_ok() {}

                    if let Err(e) = sync_schedule(&abs_config, target_exe) {
                        eprintln!("Failed to reload config: {e}");
                    }
                }
            }
            Err(e) => eprintln!("File watch error {e}"),
        }
    }

    Ok(())
}