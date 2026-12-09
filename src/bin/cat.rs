use std::path::PathBuf;
use std::io::{ self, BufWriter };
use std::process::ExitCode;
use clap::Parser;
use rusted_systems::cat::{ run, CatConfig };

#[derive(Parser, Debug)]
#[command(
    name = "cat",
    author = "psyfr",
    version = "0.1.0",
    about = "cat command")]
struct Cli {
    /// Filepath(s)
    #[arg(required = true, default_value = "-")]
    filepath: Vec<PathBuf>,

    /// Number only non-blank lines
    #[arg(short = 'b', long = "nonblank-line")]
    number_blank_line: bool,

    /// Number all lines
    #[arg(short = 'n', long = "number", conflicts_with = "number_blank_line")]
    number_line: bool,
}

fn main() -> ExitCode {
    let cli = Cli::parse();

    let config = CatConfig {
        filepath: cli.filepath,
        number_blank_line: cli.number_blank_line,
        number_line: cli.number_line,
    };

    let stdout = io::stdout();
    let mut out_handle = BufWriter::new(stdout.lock());
    let stderr = io::stderr();
    let mut err_handle = stderr.lock();

    if let Err(err) = run(config, &mut err_handle, &mut out_handle)
        && err.kind() == io::ErrorKind::BrokenPipe {
            eprintln!("cat: {err}");
            return ExitCode::FAILURE;
        }

    ExitCode::SUCCESS
}