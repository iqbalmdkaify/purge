use std::fs;
use std::io;
use std::path::Path;

/** Checks if the provided file has .txt extension */
pub fn has_txt_extension(file_path: &Path) -> bool {
    file_path.extension().is_some_and(|ext| ext == "txt")
}

/** Read the contents of the provided file, throws relevant i/o Errors */
pub fn read_from_file(file_path: &Path) -> Result<String, io::Error> {
    // if the file_path doesn't exist, it will throw an error NotFound
    let buffer = fs::read_to_string(file_path)?;

    Ok(buffer)
}
