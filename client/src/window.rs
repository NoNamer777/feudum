//! The game window. The only module that uses winit, so nothing outside it names a winit type.

use anyhow::Context;
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::window::{Window, WindowId};

/// Opens a window and returns once the player closes it.
pub fn run(title: &str) -> anyhow::Result<()> {
    let event_loop = EventLoop::new().context("could not connect to the window system")?;
    let mut app = App {
        title: title.to_owned(),
        window: None,
        error: None,
    };

    event_loop.run_app(&mut app).context("the event loop failed")?;

    app.error.map_or(Ok(()), Err)
}

struct App {
    title: String,
    /// Empty until winit says a window may be created. Dropping the window closes it.
    window: Option<Window>,
    /// winit's callbacks return nothing, so an error waits here until the event loop ends.
    error: Option<anyhow::Error>,
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }

        let attributes = Window::default_attributes().with_title(&self.title);

        match event_loop
            .create_window(attributes)
            .context("could not open the window")
        {
            Ok(window) => self.window = Some(window),
            Err(error) => {
                self.error = Some(error);
                event_loop.exit();
            }
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _window: WindowId, event: WindowEvent) {
        if event == WindowEvent::CloseRequested {
            event_loop.exit();
        }
    }
}
