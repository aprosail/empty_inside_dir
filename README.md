# Empty Inside Directory

[en(English)](./README.md) |
[zh(中文)](./README_zh.md)

Empty the contents of a directory without deleting the directory itself.
This is a simple and lightweight library with minimal functions.

## Usage

```rust
use empty_inside_dir::empty_dir;
use std::path::Path;

fn main() -> Result<(), std::io::Error> {
    let path = Path::new("./example_directory");
    empty_dir(path)?;
    Ok(())
}
```

## Features

- **Safe**: Only operates on directories, returns error for files.
- **Idempotent**: Returns `Ok(())` for non-existent paths.
- **Recursive**: Removes all contents including subdirectories.
- **Preserves Directory**: The directory itself remains intact.

## Open Source License

This crate is released under the [Apache 2.0 License](./LICENSE).
