// src/main.rs
use std::process::ExitCode;
use std::path::Path;

mod model;
mod lutris;
mod ui;
mod launcher; // Assumed to exist based on Citation 1's `crate::launcher::launch_game`

fn main() -> ExitCode {
    // Check for --list flag for CLI debugging mode
    let args: Vec<String> = std::env::args().collect();
    if args.contains(&"--list".to_string()) {
        return run_cli_list();
    }

    // Default: Run TUI
    let config_path = Path::new("config.toml");
    let cfg = if config_path.exists() {
        config::load_config(config_path)
    } else {
        toml::map::Map::new()
    };

    let lutris = lutris::LutrisSource::new(&cfg);

    // Scan only Lutris
    let mut all_games = Vec::new();
    all_games.extend(lutris.scan());

    // Launch the interactive TUI
    if let Err(e) = ui::run(all_games, false) {
        eprintln!("TUI Error: {}", e);
        return ExitCode::FAILURE;
    }

    ExitCode::SUCCESS
}

/// Runs the application in CLI list mode for quick debugging.
fn run_cli_list() -> ExitCode {
    let config_path = Path::new("config.toml");
    let cfg = if config_path.exists() {
        config::load_config(config_path)
    } else {
        toml::map::Map::new()
    };

    let lutris = lutris::LutrisSource::new(&cfg);

    let mut all_games = Vec::new();
    all_games.extend(lutris.scan());

    println!("Total games found: {}", all_games.len());
    
    for (i, game) in all_games.iter().enumerate() {
        println!("{}: {}", i, game.title);
    }

    ExitCode::SUCCESS
}

// Placeholder for config module to satisfy compiler if not already present
// In a real project, this would be in src/config.rs
mod config {
    use toml::map::Map;
    use std::path::Path;
    
    pub fn load_config(_path: &Path) -> Map<String, toml::Value> {
        // Simplified placeholder for compilation check
        Map::new()
    }
}
