// Voorkomt een extra consolevenster op Windows in release-builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    // `--mcp`: geen venster, maar de AI-koppeling voor bijv. de Claude-app (B72), via stdin/stdout.
    if std::env::args().any(|a| a == "--mcp") {
        std::process::exit(arnet_command_center_lib::run_mcp());
    }
    arnet_command_center_lib::run()
}
