//! libcosmic app shell for the RV64 emulator GUI.
//!
//! Step 1: window shell only — title, dark theme, a placeholder
//! body. The emulator thread (step 2), terminal (step 3), display
//! (step 4) and registers / file loading (step 5) attach here.

use cosmic::app::{Core, Task};
use cosmic::widget;
use cosmic::{Application, Element};

/// Messages the UI handles. Extended in later steps.
#[derive(Debug, Clone)]
pub enum Message {
    /// No-op placeholder so the shell compiles with a real enum.
    None,
}

pub struct App {
    core: Core,
}

impl Application for App {
    type Executor = cosmic::executor::Default;
    type Flags = ();
    type Message = Message;

    const APP_ID: &'static str = "org.rv64emu.Rv64EmuGui";

    fn core(&self) -> &Core {
        &self.core
    }

    fn core_mut(&mut self) -> &mut Core {
        &mut self.core
    }

    fn init(mut core: Core, _flags: Self::Flags) -> (Self, Task<Self::Message>) {
        core.window.show_headerbar = true;
        core.window.header_title = "RV64 Emulator".to_string();
        // Dark theme: the emulator GUI is a developer tool; match
        // Pluto's dark default rather than following the system.
        // (Theme is applied via a command, as Pluto does in
        // `apply_theme_pref` — there is no `Core::set_theme`.)
        (
            Self { core },
            cosmic::command::set_theme(cosmic::Theme::dark()),
        )
    }

    fn subscription(&self) -> cosmic::iced::Subscription<Self::Message> {
        cosmic::iced::Subscription::none()
    }

    fn update(&mut self, message: Self::Message) -> Task<Self::Message> {
        match message {
            Message::None => Task::none(),
        }
    }

    fn view(&self) -> Element<'_, Self::Message> {
        let content = widget::column(vec![
            widget::text::heading("RV64 Emulator").into(),
            widget::text(
                "No program loaded. The emulator thread, terminal, display, \
                 and registers views land in steps 2-5.",
            )
            .into(),
        ])
        .spacing(12)
        .padding(16);
        widget::container(content).into()
    }
}
