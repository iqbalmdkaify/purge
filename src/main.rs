use clap::Parser;
use purge::executor::{Executor, RealExecutor};
use purge::io_handler::{has_txt_extension, read_from_file};
use purge::parser::{CleanUpList, build_data};
use std::io::ErrorKind;
use std::process::ExitCode;

#[derive(Debug, Parser)]
struct CliArgs {
    #[arg(short)]
    file_path: String,
}

fn main() -> ExitCode {
    /* USAGE:
     * purge -f <cleanup_filename.txt>
     * e.g. purge -f ~/Downloads/file.txt
     */

    // Get the cleanup file path from CLI arg
    let args = CliArgs::parse();

    // validate the supported file extension
    match has_txt_extension(&args.file_path.as_ref()) {
        true => {}
        // End the program abruptly
        false => panic!("The program only supports .txt files!"),
    };

    // get each entry line from the file and check for errors
    let file_contents: String = match read_from_file(&args.file_path.as_ref()) {
        Ok(contents) => contents,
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

    // Actual cleanup list to process
    let list: CleanUpList = build_data(&file_contents);

    for rejected_paths in list.rejected.iter() {
        println!("{rejected_paths:?}");
    }

    for accepted_paths in list.candidates.iter() {
        println!("{accepted_paths:?}");
    }

    // ops on entries are moved to the trash, intended behavior
    if let Err(e) = RealExecutor::purge(list) {
        eprintln!("{e:?}");
        return ExitCode::FAILURE;
    }

    ExitCode::SUCCESS
}
