#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use rand::seq::IteratorRandom;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::error::Error;

use config_parser::Config;

fn main() -> Result<(), Box<dyn Error>> {
    //Read Config (Will eventually include options other than directory, such as API calls)
    let config_path = Config::default_path()?;
    let config = Config::load(config_path)?;

    //Get random image
    match get_random_image_dir(&config.directory)? { //Display image if found
        Some(image_path) => {
            println!("Random image: {}", image_path.display());
            apply_wallpaper(&image_path, config.wallpaper_mode)?;
        }
        None => eprintln!("No images found in directory"),
    };

    Ok(())
}

fn get_random_image_dir<P: AsRef<Path>>(directory: P) -> io::Result<Option<PathBuf>> {
    //Get random image from directory
    let mut rng = rand::rng();

    //return image path
    let image = fs::read_dir(directory)?
        .filter_map(|entry| entry.ok()) //Filter for only valid entries and map them to the data type of T in Ok(T)
        .map(|entry| entry.path()) //Map the entries to PathBuf data type
        .filter(|path| path.is_file() && is_valid_extension(path)) //Filter for only valid image files
        .choose(&mut rng); //Choose a random image from the filtered list
    Ok(image)
}

fn is_valid_extension(path: &Path) -> bool {
    let image_extensions = ["jpg", "jpeg", "png", "bmp", "gif"];
    let Some(ext) = path.extension().and_then(|e| e.to_str()) else { //Get the extension and convert to string
        return false; // Return false if there is no extension
    };

    image_extensions.contains(&ext.to_ascii_lowercase().as_str()) // Check if the extension is valid and return true or false
}

fn apply_wallpaper(image_path: &Path, wallpaper_mode: wallpaper::Mode) -> Result<(), Box<dyn Error>> {
    let path_str = image_path.to_str().ok_or("Invalid path")?;

    wallpaper::set_from_path(path_str)?;
    wallpaper::set_mode(wallpaper_mode)?;
    
    Ok(())
}
