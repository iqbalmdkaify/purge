use clap::Parser;
use purge::io_handler::{check_for_txt_extension, read_from_file, validate_cleanup_file_path};
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Debug, Parser)]
struct CliArgs {
    #[arg(short)]
    file_path: String,
}

struct PathsToClean {
    paths: Vec<PathBuf>,
}

fn main() -> ExitCode {
    // Get the cleanup file path from CLI arg
    let args = CliArgs::parse();

    // validate the path
    match validate_cleanup_file_path(&args.file_path.as_ref()) {
        Ok(true) => {}
        Ok(false) => {
            eprintln!("The provided file path doesn't exists");
        }
        Err(e) => eprint!("{e}"),
    };

    // validate the supported file extension
    match check_for_txt_extension(&args.file_path.as_ref()) {
        true => {}
        false => eprintln!("The program only supports .txt files"),
    }

    // get each entry line from the file and have it in its struct
    let cleanup_list = read_from_file(&args.file_path.as_ref()).unwrap();

    for non_skipped_paths in cleanup_list.provided_paths.iter() {
        println!("{non_skipped_paths:?}");
    }

    for skipped_paths in cleanup_list.skipped_paths.iter() {
        println!("{skipped_paths:?}");
    }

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

    ExitCode::SUCCESS
}

fn commad_one(path: &PathBuf) -> () {
    println!("cleaning whitespace on: {path:?}");
}

fn commad_two(path: &PathBuf) -> () {
    println!("removing on: {path:?}");
}
