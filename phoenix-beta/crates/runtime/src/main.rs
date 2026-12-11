use std::{
    env, fs,
    error::Error,
    path::PathBuf,
    process::ExitCode,
    sync::Arc,
};

use vencord_phoenix_runtime::{ConsoleHost, Engine};

fn run() -> Result<(), Box<dyn Error>> {
    let path = env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .ok_or("usage: vencord-phoenix-beta <plugin.js>")?;

    let source = fs::read_to_string(&path)?;
    let mut engine = Engine::new(Arc::new(ConsoleHost))?;
    let manifest = engine.load_plugin(&source)?;

    println!(
        "Loaded {} v{}",
        manifest.name,
        manifest.version.as_deref().unwrap_or("unknown")
    );

    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Vencord Phoenix beta: {error}");
            ExitCode::FAILURE
        }
    }
}
