mod app;
mod components;
mod content;
mod pages;

// Run the build script's parser tests as part of `cargo test`.
#[cfg(test)]
#[allow(dead_code)]
#[path = "../build/parse.rs"]
mod build_parse;

fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(app::App);
}
