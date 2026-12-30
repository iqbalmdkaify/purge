use clap::Parser;
use purge::io_handler::{CleanUpList, has_txt_extension, read_from_file};
use std::io::ErrorKind;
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

    // validate the supported file extension
    match has_txt_extension(&args.file_path.as_ref()) {
        true => {}
        // End the program abruptly
        false => panic!("The program only supports .txt files!"),
    };

    // get each entry line from the file and check for errors
    let cleanup_list: CleanUpList = match read_from_file(&args.file_path.as_ref()) {
        Ok(list) => list,
        Err(e) => match e.kind() {
            ErrorKind::NotFound => {
                eprintln!("provided cleanup file doesn't exists.");
                return ExitCode::FAILURE;
            }
            _ => {
                eprintln!("{e}");
                return ExitCode::FAILURE;
            }
        },
    };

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
