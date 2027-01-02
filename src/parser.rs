use std::path::PathBuf;

pub struct CleanUpList {
    pub candidates: Vec<PathBuf>,
    pub rejected: Vec<PathBuf>,
}

impl CleanUpList {
    fn new() -> Self {
        Self {
            candidates: Vec::new(),
            rejected: Vec::new(),
        }
    }

    /** Adds a path entry to the list */
    fn accept(&mut self, file_path: &str) -> &mut Self {
        self.candidates.push(PathBuf::from(file_path));

        self
    }

    /** Avoids silent dropping of paths */
    fn reject(&mut self, file_path: &str) -> &mut Self {
        self.rejected.push(PathBuf::from(file_path));

        self
    }
}

/** Builds the struct from the contents */
pub fn build_data(content: &str) -> CleanUpList {
    let mut list: CleanUpList = CleanUpList::new();

    for line in content.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let path = PathBuf::from(line);

        // only absolute path entries gets accepted for further possible
        // ops
        match path.is_absolute() {
            true => list.accept(line),
            false => list.reject(line),
        };
    }

    list
}
