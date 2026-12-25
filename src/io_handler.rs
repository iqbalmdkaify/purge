use std::fs::exists;
use std::path::{Path, PathBuf};

struct _CleanUpList {
    provided_paths: Vec<PathBuf>,
}

impl _CleanUpList {
    fn _add(&mut self, file_path: &str) -> &mut Self {
        self.provided_paths.push(PathBuf::from(file_path));

        self
    }
}

/** Checks if the provided path to file is valid before proceeding */
pub fn validate_cleanup_file_path(file_path: &Path) -> Result<bool, String> {
    match exists(file_path) {
        Ok(val) => Ok(val),
        Err(e) => Err(e.to_string()),
    }
}

/** Checks if the provided file has .txt extension */
pub fn check_for_txt_extension(file_path: &Path) -> bool {
    file_path.extension().is_some_and(|ext| ext == "txt")
}

/*
 * purge -f <cleanup_filename.txt>
 * e.g. purge -f ~/Downloads/file.txt
 */
