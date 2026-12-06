# Notes

## Error Handling & Options
- Rust has no `try / catch`. Use `Result<T, E>` to switch between `Ok(value)` (it worked) and `Err(error)` (something went wrong).
- `?` says: if `Result` succeeds, unwrap the contents and continue; otherwise, exit immediately and pass that error upward.
- Rust also doesn't have `null` or `None` floating around randomly, so we use `Option<T>`:
  - `Some(value)` — Found something.
  - `None` — Found nothing.
- `match` is like a switch statement. It forces us to handle all possible cases (like `Some` and `None`).
- `let Some(val) = option else { return ... };` is a clean way to unwrap an `Option` or bail out early if it is `None`.

## Returns & Syntax
- Rust uses implicit returns: the **final expression** at the end of a function or block without a semicolon is automatically returned.
- Lines ending with a semicolon `;` are statements that throw away their result (evaluating to `()`, the unit type).

## Iterator Pipeline (How the Randomizer Filters Files)
```rust
let image = fs::read_dir(directory)?
    .filter_map(|entry| entry.ok())                           // Keep valid entries and unwrap T from Ok(T)
    .map(|entry| entry.path())                                // Map each entry to an owned PathBuf
    .filter(|path| path.is_file() && is_valid_extension(path)) // Keep only actual files with valid image extensions
    .choose(&mut rng);                                        // Pick one random item from whatever survived (returns Option<PathBuf>)
```
- `.filter_map(|entry| entry.ok())`: Filters out unreadable entries (`Err`) and unwraps the valid ones (`Ok(T)`).
- `.map(|entry| entry.path())`: Converts each directory entry into a `PathBuf`.
- `.filter(|path| path.is_file() && is_valid_extension(path))`: Keeps only files (ignoring folders) whose extension matches our supported list (`jpg`, `jpeg`, `png`, `bmp`, `gif`).
- `.choose(&mut rng)`: Picks one random item from whatever survived the filters.

- The previous codeblock could be conceptualized as the following pseudo code, and could be written in rust as a for loop like this just as validly, however the iterator avoids building an array or vector in memory by using streams:
```
images = []

for each image in directory {
    if (entry is ok) {
        entry = ok.type()
        path = entry.path()
        if (path.isValid()) {
            images.add(path)
        }
    }
}

return images[randomIndex]
```

## Paths & Generics
- `PathBuf`: An owned, editable file path (similar to `String`).
- `&Path`: A temporary, read-only view into a path (similar to `&str`). Since `is_valid_extension` and `apply_wallpaper` only read the path, they borrow `&Path` instead of taking ownership.
- `<P: AsRef<Path>>`: Makes a function generic so it accepts anything that can be viewed as a path (`&Path`, `PathBuf`, `String`, or `&str`).

## Structs and Impls
- A Struct is a pretty simple set of typed data values
- an impl attaches functions/methods to a struct, essentially allowing us to build up a Class

## Scoping
- The `mod` keyword creates a codeblock with its own scope - like an internal package