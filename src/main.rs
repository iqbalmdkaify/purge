use std::path::PathBuf;

struct PathsToClean {
    paths: Vec<PathBuf>,
}

fn main() {
    let mut mock_data: PathsToClean = PathsToClean { paths: Vec::new() };

    mock_data.paths.push(PathBuf::from("path_1"));
    mock_data.paths.push(PathBuf::from("path_2"));

    println!("Hello, world!");
}
