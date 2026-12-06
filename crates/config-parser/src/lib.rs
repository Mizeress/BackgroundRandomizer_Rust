use serde::Deserialize;
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Deserialize)]
struct RawConfig {
    directory: String,
    wallpaper_mode: String,
    interval_minutes: u32,
}

pub struct Config {
    pub directory: PathBuf,
    pub wallpaper_mode: wallpaper::Mode,
    pub interval_minutes: u32,
}

impl Config {
    pub fn load<P: AsRef<Path>>(path: P) -> Result<Self, Box<dyn Error>> {
        // Read file contents
        let contents = fs::read_to_string(path)?;

        // Get the raw config from the file contents
        let raw_config: RawConfig = toml::from_str(&contents)?;

        // Validate and convert to the final Config struct
        let wallpaper_mode = match raw_config.wallpaper_mode.to_ascii_lowercase().as_str() {
            "center" => wallpaper::Mode::Center,
            "crop" => wallpaper::Mode::Crop,
            "fit" => wallpaper::Mode::Fit,
            "span" => wallpaper::Mode::Span,
            "stretch" => wallpaper::Mode::Stretch,
            "tile" => wallpaper::Mode::Tile,
            _ => return Err("Invalid wallpaper mode in config".into()),
        };

        println!("Config loaded: directory = {}, wallpaper_mode = {:?}, interval_minutes = {}", raw_config.directory, wallpaper_mode, raw_config.interval_minutes);

        Ok(Config {
            directory: PathBuf::from(raw_config.directory),
            wallpaper_mode,
            interval_minutes: raw_config.interval_minutes,
        })
    }

    pub fn default_path() -> Result<PathBuf, Box<dyn Error>> {
        let config_dir = dirs::config_dir()
            .ok_or("Could not determine OS config directory")?;
        Ok(config_dir.join("random-bg").join("config.toml"))
    }
}