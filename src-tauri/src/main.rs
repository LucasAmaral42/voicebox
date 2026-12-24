#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    // Subcomandos elevados DEVEM ser interceptados antes do Tauri / `single-instance`
    // para não serem redirecionados à instância não-elevada na bandeja.
    let args: Vec<String> = std::env::args().collect();

    if args.iter().any(|a| a == "--elevated-setup") {
        let user_sid = args
            .windows(2)
            .find(|w| w[0] == "--user-sid")
            .map(|w| w[1].clone())
            .unwrap_or_default();
        let error_file = args
            .windows(2)
            .find(|w| w[0] == "--error-file")
            .map(|w| w[1].clone());

        if user_sid.is_empty() {
            std::process::exit(2);
        }

        let code = match voicebox_lib::apo::setup::run_elevated_setup_cli(&user_sid) {
            Ok(()) => 0,
            Err(err) => {
                if let Some(path) = error_file {
                    let _ = std::fs::write(path, err);
                }
                1
            }
        };
        std::process::exit(code);
    }

    if args.iter().any(|a| a == "--uninstall-cleanup") {
        let code = match voicebox_lib::apo::setup::run_uninstall_cleanup_cli() {
            Ok(()) => 0,
            Err(_) => 1,
        };
        std::process::exit(code);
    }

    voicebox_lib::run();
}
