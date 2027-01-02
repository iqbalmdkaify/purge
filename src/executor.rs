use crate::parser::CleanUpList;
use trash::delete;

pub trait Executor {
    /** Main deletion ops for each entry */
    fn purge(list: CleanUpList) -> Result<(), String>;
}

pub struct RealExecutor;

impl Executor for RealExecutor {
    /** NOTE: Returns Ok(()) or error for now.
     *  In v1, it will show how much space is freed.
     */
    fn purge(list: CleanUpList) -> Result<(), String> {
        // only the file type entries are handled at the moment

        for entry in list.candidates.iter() {
            // check for symlink metadata
            // permission errors, etc are propagated upwards
            let metadata = std::fs::symlink_metadata(entry).map_err(|e| e.to_string())?;

            // if symlink, report it as error
            if metadata.is_symlink() {
                return Err(String::from("path is symlink"));
            }

            // canonicalize the path
            let entry = std::fs::canonicalize(entry).map_err(|e| e.to_string())?;

            // use the trash crate to move the file to trash -> not
            // deleting it permanently
            delete(entry).map_err(|e| e.to_string())?;
        }

        Ok(())
    }
}
