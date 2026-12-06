use serde::Deserialize;
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Deserialize)]
struct RawConfig {
    directory: String,
    wallpaper_mode: String,
}

pub struct Config {
    pub directory: PathBuf,
    pub wallpaper_mode: wallpaper::Mode,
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

        Ok(Config {
            directory: PathBuf::from(raw_config.directory),
            wallpaper_mode,
        })
    }
}