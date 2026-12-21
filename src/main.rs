use std::path::PathBuf;

struct PathsToClean {
    paths: Vec<PathBuf>,
}

fn main() {
    // mock data initialization
    let mut mock_data: PathsToClean = PathsToClean { paths: Vec::new() };

    mock_data.paths.push(PathBuf::from("path_1"));
    mock_data.paths.push(PathBuf::from("path_2"));

    // ingesting the mock --> SKIP since its not a file read

    // each entry
    for path_to_clean in mock_data.paths.iter() {
        println!("{path_to_clean:?}");
        commad_one(path_to_clean.into());
        commad_two(path_to_clean.into());
    }

    println!("program exits here");
}

fn commad_one(path: &PathBuf) -> () {
    println!("cleaning whitespace on: {path:?}");
}

fn commad_two(path: &PathBuf) -> () {
    println!("removing on: {path:?}");
}
