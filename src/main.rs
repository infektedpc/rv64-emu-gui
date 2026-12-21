mod app;
mod emu_thread;

fn main() -> cosmic::iced::Result {
    // Renderer backend visibility: wgpu compiled in, but iced
    // silently falls back to software (tiny-skia) if adapter
    // fails — log requested backend so slow UI is diagnosable.
    eprintln!(
        "rv64-emu-gui: renderer backend requested: {} (WGPU_BACKEND={:?}); wgpu compiled in, software fallback silent in iced",
        std::env::var("ICED_BACKEND").unwrap_or_else(|_| "wgpu (default)".to_string()),
        std::env::var("WGPU_BACKEND").ok(),
    );
    cosmic::app::run::<app::App>(
        cosmic::app::Settings::default().client_decorations(true),
        (),
    )
}
