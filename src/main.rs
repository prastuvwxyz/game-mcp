use std::process::ExitCode;

fn main() -> ExitCode {
    game_mcp::handler::cli::run().unwrap_or_else(|error| {
        eprintln!("error: {error:#}");
        ExitCode::FAILURE
    })
}
