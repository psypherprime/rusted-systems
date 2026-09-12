use std::process::ExitCode;
use std::env::args;
use rusted_systems::utils::echo::echo;

fn main() -> ExitCode {
    let args: Vec<String> = args().collect();
    echo(&args).expect("TODO: handle echo error cases");
    ExitCode::SUCCESS
}
