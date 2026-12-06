use std::io::{self, BufWriter};
use std::process::ExitCode;
use clap::Parser;
use rusted_systems::echo::{ run, EchoConfig };

#[derive(Parser, Debug)]
#[command(
    name = "echo",
    author = "psyfr",
    version = "0.1.0",
    about = "echo command")]
struct Cli {
    /// Input Text
    #[arg(required = true)]
    text: Vec<String>,

    /// Do not print trailing line
    #[arg(short = 'n')]
    omit_newline: bool,
}

fn main() -> ExitCode {
    let cli = Cli::parse();

    let config = EchoConfig {
        text: cli.text,
        omit_newline: cli.omit_newline,
    };

    let stdout = io::stdout();
    let mut handle = BufWriter::new(stdout.lock());

    if let Err(err) = run(&mut handle, config) {
        if err.kind() == io::ErrorKind::BrokenPipe {
            eprintln!("Broken pipe");
            return ExitCode::FAILURE;
        }
    }

    ExitCode::SUCCESS
}