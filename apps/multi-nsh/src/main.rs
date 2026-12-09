#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(target_os = "windows")]
fn main() -> std::process::ExitCode {
    use nsh_platform_windows::{AppOptions, AppSource, Root, run_app};
    run_app(
        AppSource::Rust(Root::of::<multi_nsh::App>()),
        AppOptions {
            title: "GitHub Fork 同步".to_owned(),
            app_id: "com.githubforksync.nsh".to_owned(),
            size: (1180, 760),
            ..AppOptions::default()
        },
    )
}

#[cfg(not(target_os = "windows"))]
fn main() {
    eprintln!("multi-nsh: build this app with the nsh CLI for non-Windows targets");
}
