use std::process::ExitCode;

pub fn echo(args: &[String]) -> Result<ExitCode, ExitCode> {
    println!("{:?}", args);
    Ok(ExitCode::SUCCESS) // Fix the error propagation branch
}