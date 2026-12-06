#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    if let Err(error) = github_fork_sync_dioxus::run() {
        eprintln!("github-fork-sync-dioxus: {error:#}");
    }
}
