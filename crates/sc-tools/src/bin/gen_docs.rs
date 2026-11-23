use std::env;
use std::fs;
use std::path::Path;
use std::process::ExitCode;

fn main() -> ExitCode {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..");
    let edge = root.join("fixtures").join("docs").join("edge");
    if let Err(error) = fs::create_dir_all(&edge) {
        eprintln!("create_dir_all failed: {error}");
        return ExitCode::FAILURE;
    }
    let files = match sc_parser::fixture_gen::encrypted_pdfs() {
        Ok(files) => files,
        Err(error) => {
            eprintln!("fixture_gen failed: {error}");
            return ExitCode::FAILURE;
        }
    };
    for (name, bytes) in files {
        let path = edge.join(name);
        if let Err(error) = fs::write(&path, bytes) {
            eprintln!("write {} failed: {error}", path.display());
            return ExitCode::FAILURE;
        }
        println!("{}", path.display());
    }
    ExitCode::SUCCESS
}
