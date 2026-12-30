use std::fs::{self, exists};
use std::path::{Path, PathBuf};

pub struct CleanUpList {
    pub provided_paths: Vec<PathBuf>,
    pub skipped_paths: Vec<PathBuf>,
}

impl CleanUpList {
    /** Add a path entry to the list */
    fn add(&mut self, file_path: &str) -> &mut Self {
        self.provided_paths.push(PathBuf::from(file_path));

        self
    }

    /** Adds skipped paths which are rejected by the handler.
     *  Avoids silent dropping of paths
     */
    fn skip(&mut self, file_path: &str) -> &mut Self {
        self.skipped_paths.push(PathBuf::from(file_path));

        self
    }

    fn new() -> Self {
        Self {
            provided_paths: Vec::new(),
            skipped_paths: Vec::new(),
        }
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
pub fn has_txt_extension(file_path: &Path) -> bool {
    file_path.extension().is_some_and(|ext| ext == "txt")
}

/** Read the contents of the provided file and have it in a dedicated list */
pub fn read_from_file(file_path: &Path) -> Result<CleanUpList, String> {
    let mut list = CleanUpList::new();

    let buffer = fs::read_to_string(file_path).map_err(|e| e.to_string())?;

    buffer
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .for_each(|l| {
            match PathBuf::from(l).is_absolute() {
                true => list.add(l),

                // if the path is not absolute, the entry is added to skipped
                false => list.skip(l),
            };
        });

    Ok(list)
}

/*
 * purge -f <cleanup_filename.txt>
 * e.g. purge -f ~/Downloads/file.txt
 */
