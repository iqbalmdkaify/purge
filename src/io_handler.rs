use std::fs;
use std::io;
use std::path::{Path, PathBuf};

pub struct CleanUpList {
    pub provided_paths: Vec<PathBuf>,
    // FIXME
    #[deprecated(
        since = "0.1.0",
        note = "Expand the path internally if its not absolute"
    )]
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

// FIXME: io_handler was supposed to handle the input file only
// Parser layer manages each entry

/** Checks if the provided file has .txt extension */
pub fn has_txt_extension(file_path: &Path) -> bool {
    file_path.extension().is_some_and(|ext| ext == "txt")
}

/** Read the contents of the provided file and have it in a dedicated list */
pub fn read_from_file(file_path: &Path) -> Result<CleanUpList, io::Error> {
    let mut list = CleanUpList::new();

    // if the file_path doesn't exist, it will throw an error NotFound
    let buffer = fs::read_to_string(file_path)?;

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
