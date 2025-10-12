use std::path::Path;

/// Empty the contents of a directory without deleting the directory itself.
///
/// 1. When the path is not a directory, it will return `Err`.
/// 2. When the path not exist, nothing will happen, it will return `Ok`.
/// 3. Only when the path is an existing directory, it will empty inside.
pub fn empty_dir(path: impl AsRef<Path>) -> Result<(), std::io::Error> {
    let path = path.as_ref();
    if !path.exists() {
        return Ok(());
    } else if !path.is_dir() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            format!("not a directory: {}", path.display()),
        ));
    }

    for entry in std::fs::read_dir(path)? {
        let entry = entry?;
        let entry_path = entry.path();
        if entry_path.is_dir() {
            std::fs::remove_dir_all(&entry_path)?;
        } else {
            std::fs::remove_file(&entry_path)?;
        }
    }

    Ok(())
}

#[cfg(test)]
pub mod test {
    use super::*;
    use std::fs::{self, File};
    use tempfile::tempdir;

    #[test]
    fn path_not_exist() {
        let temp_dir = tempdir().unwrap();
        let nonexistent_path = temp_dir.path().join("nonexistent");
        assert!(empty_dir(&nonexistent_path).is_ok());
    }

    #[test]
    fn path_is_file() {
        let temp_dir = tempdir().unwrap();
        let file_path = temp_dir.path().join("test_file.txt");
        File::create(&file_path).unwrap();
        assert!(empty_dir(&file_path).is_err());
    }

    #[test]
    fn originally_empty_dir() {
        let temp_dir = tempdir().unwrap();
        assert!(empty_dir(temp_dir.path()).is_ok());
        assert!(temp_dir.path().exists());
        assert!(temp_dir.path().is_dir());
    }

    #[test]
    fn normal() {
        let temp_dir = tempdir().unwrap();
        File::create(temp_dir.path().join("file1.txt")).unwrap();
        File::create(temp_dir.path().join("file2.txt")).unwrap();

        assert!(empty_dir(temp_dir.path()).is_ok());
        assert!(temp_dir.path().exists());
        assert!(temp_dir.path().is_dir());
        assert!(fs::read_dir(temp_dir.path()).unwrap().count() == 0);
    }

    #[test]
    fn nested() {
        let temp_dir = tempdir().unwrap();

        let sub_dir = temp_dir.path().join("subdir");
        fs::create_dir(&sub_dir).unwrap();
        File::create(sub_dir.join("nested_file.txt")).unwrap();
        File::create(temp_dir.path().join("root_file.txt")).unwrap();

        assert!(empty_dir(temp_dir.path()).is_ok());
        assert!(temp_dir.path().exists());
        assert!(temp_dir.path().is_dir());
        assert!(fs::read_dir(temp_dir.path()).unwrap().count() == 0);
    }

    #[test]
    fn with_path_buf() {
        let temp_dir = tempdir().unwrap();
        let path_buf = temp_dir.path().to_path_buf();

        File::create(temp_dir.path().join("file1.txt")).unwrap();
        File::create(temp_dir.path().join("file2.txt")).unwrap();

        assert!(empty_dir(path_buf).is_ok());
        assert!(temp_dir.path().exists());
        assert!(temp_dir.path().is_dir());
        assert!(fs::read_dir(temp_dir.path()).unwrap().count() == 0);
    }

    #[test]
    fn with_string() {
        let temp_dir = tempdir().unwrap();
        let path_string = temp_dir.path().to_string_lossy().to_string();

        File::create(temp_dir.path().join("file1.txt")).unwrap();
        File::create(temp_dir.path().join("file2.txt")).unwrap();

        assert!(empty_dir(path_string).is_ok());
        assert!(temp_dir.path().exists());
        assert!(temp_dir.path().is_dir());
        assert!(fs::read_dir(temp_dir.path()).unwrap().count() == 0);
    }

    #[test]
    fn with_str() {
        let temp_dir = tempdir().unwrap();
        let path_str = temp_dir.path().to_str().unwrap();

        File::create(temp_dir.path().join("file1.txt")).unwrap();
        File::create(temp_dir.path().join("file2.txt")).unwrap();

        assert!(empty_dir(path_str).is_ok());
        assert!(temp_dir.path().exists());
        assert!(temp_dir.path().is_dir());
        assert!(fs::read_dir(temp_dir.path()).unwrap().count() == 0);
    }
}
