#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::io;
use std::process::ExitCode;

#[cfg(target_os = "windows")]
fn attach_parent_console() {
    const ATTACH_PARENT_PROCESS: u32 = 0xFFFF_FFFF;
    #[link(name = "kernel32")]
    extern "system" {
        fn AttachConsole(dw_process_id: u32) -> i32;
    }
    // SAFETY: Standard Win32 call that attaches to the parent process console if present.
    unsafe {
        let _ = AttachConsole(ATTACH_PARENT_PROCESS);
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();

    if args.is_empty() || matches!(args[0].as_str(), "gui" | "ui") {
        #[cfg(feature = "desktop")]
        {
            if let Err(err) = matrix_calculator::gui::run_native() {
                #[cfg(target_os = "windows")]
                attach_parent_console();
                eprintln!("Error: {err}");
                return ExitCode::FAILURE;
            }
            return ExitCode::SUCCESS;
        }
        #[cfg(not(feature = "desktop"))]
        {
            #[cfg(target_os = "windows")]
            attach_parent_console();
            eprintln!("Error: built without the 'desktop' GUI feature. Pass 'cli', 'web', or a calculation subcommand.");
            return ExitCode::FAILURE;
        }
    }

    #[cfg(target_os = "windows")]
    attach_parent_console();

    if matches!(args[0].as_str(), "cli" | "repl") {
        let stdin = io::stdin();
        let stdout = io::stdout();
        let mut reader = stdin.lock();
        let mut writer = stdout.lock();
        if let Err(err) = matrix_calculator::cli::run_interactive(&mut reader, &mut writer) {
            eprintln!("Error: {err}");
            return ExitCode::FAILURE;
        }
        return ExitCode::SUCCESS;
    }

    if matches!(args[0].as_str(), "web" | "serve") {
        let cfg = match matrix_calculator::cli::parse_ui_args(&args[1..]) {
            Ok(cfg) => cfg,
            Err(err) => {
                eprintln!("Error: {err}");
                return ExitCode::FAILURE;
            }
        };
        if let Err(err) = matrix_calculator::web::serve_ui(
            &cfg.host,
            cfg.port,
            cfg.port_explicit,
            cfg.open_browser,
        ) {
            eprintln!("Error: {err}");
            return ExitCode::FAILURE;
        }
        return ExitCode::SUCCESS;
    }

    let stdout = io::stdout();
    let mut writer = stdout.lock();
    if let Err(err) = matrix_calculator::cli::run_args(&args, &mut writer) {
        eprintln!("Error: {err}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
