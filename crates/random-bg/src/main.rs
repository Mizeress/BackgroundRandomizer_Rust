use rand::seq::IteratorRandom;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

fn main() -> io::Result<()> {
    //Read Config
    let random_strategy = "directory"; // Placeholder for random strategy
    let directory = r"path\to\directory"; // Placeholder for directory path

    //Get random image
    match get_random_image_dir(Path::new(directory))? { //Display image if found
        Some(image_path) => println!("Random image: {}", image_path.display()),
        None => eprintln!("No images found in directory"),
    };

    //Apply wallpaper
    // apply_wallpaper(&imagePath);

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

fn apply_wallpaper(image_path: &Path) {
    //Apply wallpaper using image path
}
