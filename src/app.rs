use std::sync::Arc;
use std::time::Instant;

use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::{Fullscreen, Window};

use crate::config::Config;
use crate::events::handle_input;
use crate::graphics::Graphics;

#[cfg(not(target_os = "android"))]
pub fn run<F>(config: Config, update: F)
where
    F: FnMut(&mut Graphics) + 'static,
{
    let event_loop = match EventLoop::<()>::new() {
        Ok(event_loop) => event_loop,
        Err(err) => {
            eprintln!("[cici] failed to create the event loop: {err}");
            return;
        }
    };
    run_event_loop(event_loop, config, update);
}

#[cfg(target_os = "android")]
pub fn run<F>(_config: Config, _update: F)
where
    F: FnMut(&mut Graphics) + 'static,
{
    panic!("on Android use cici::run_android(config, android_app, update)");
}

#[cfg(target_os = "android")]
pub fn run_android<F>(
    config: Config,
    android_app: winit::platform::android::activity::AndroidApp,
    update: F,
) where
    F: FnMut(&mut Graphics) + 'static,
{
    use winit::platform::android::EventLoopBuilderExtAndroid;

    let event_loop = match EventLoop::<()>::builder()
        .with_android_app(android_app)
        .build()
    {
        Ok(event_loop) => event_loop,
        Err(err) => {
            eprintln!("[cici] failed to create the Android event loop: {err}");
            return;
        }
    };
    run_event_loop(event_loop, config, update);
}

fn run_event_loop<F>(event_loop: EventLoop<()>, config: Config, update: F)
where
    F: FnMut(&mut Graphics) + 'static,
{
    event_loop.set_control_flow(ControlFlow::Wait);

    let mut app = App {
        config,
        update,
        window: None,
        gfx: None,
        last: Instant::now(),
        start: Instant::now(),
        occluded: false,
    };

    if let Err(err) = event_loop.run_app(&mut app) {
        eprintln!("[cici] event loop error: {err}");
    }
}

pub fn run_state<S, F>(config: Config, state: S, mut update: F)
where
    S: 'static,
    F: FnMut(&mut S, &mut Graphics) + 'static,
{
    let mut state = state;
    run(config, move |gfx| update(&mut state, gfx));
}

#[cfg(target_os = "android")]
pub fn run_state_android<S, F>(
    config: Config,
    android_app: winit::platform::android::activity::AndroidApp,
    state: S,
    mut update: F,
) where
    S: 'static,
    F: FnMut(&mut S, &mut Graphics) + 'static,
{
    let mut state = state;
    run_android(config, android_app, move |gfx| update(&mut state, gfx));
}

struct App<F> {
    config: Config,
    update: F,
    window: Option<Arc<Window>>,
    gfx: Option<Graphics>,
    last: Instant,
    start: Instant,
    occluded: bool,
}

impl<F> App<F>
where
    F: FnMut(&mut Graphics) + 'static,
{
    fn draw_frame(&mut self) {
        if self.gfx.is_none() {
            return;
        }

        let minimized = self
            .window
            .as_ref()
            .and_then(|window| window.is_minimized())
            .unwrap_or(false);
        if self.occluded || minimized {
            self.last = Instant::now();
            return;
        }

        let now = Instant::now();
        let mut dt = (now - self.last).as_secs_f32();
        if !dt.is_finite() || dt < 0.0 {
            dt = 0.0;
        }
        dt = dt.min(0.25);
        self.last = now;
        let elapsed = (now - self.start).as_secs_f32();

        let gfx = self.gfx.as_mut().unwrap();
        gfx.begin_frame(dt, elapsed);
        let update = &mut self.update;
        update(gfx);
        if let Err(err) = gfx.present() {
            eprintln!("[cici] render error: {err}");
        }

        if let Some(window) = &self.window {
            window.request_redraw();
        }
    }
}

impl<F> ApplicationHandler<()> for App<F>
where
    F: FnMut(&mut Graphics) + 'static,
{
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.gfx.is_some() {
            if let Some(window) = &self.window {
                window.request_redraw();
            }
            return;
        }

        let attributes = Window::default_attributes()
            .with_title(self.config.title.clone())
            .with_inner_size(LogicalSize::new(self.config.width, self.config.height))
            .with_resizable(self.config.resizable);

        let attributes = if self.config.fullscreen {
            attributes.with_fullscreen(Some(Fullscreen::Borderless(None)))
        } else {
            attributes
        };

        let window = match event_loop.create_window(attributes) {
            Ok(window) => Arc::new(window),
            Err(err) => {
                eprintln!("[cici] failed to create a window: {err}");
                event_loop.exit();
                return;
            }
        };

        match pollster::block_on(Graphics::new(window.clone(), self.config.clone())) {
            Ok(gfx) => {
                self.window = Some(window);
                self.gfx = Some(gfx);
                self.last = Instant::now();
                self.start = Instant::now();
                if let Some(window) = &self.window {
                    window.request_redraw();
                }
            }
            Err(err) => {
                eprintln!("[cici] failed to initialize the renderer: {err}");
                event_loop.exit();
            }
        }
    }

    fn suspended(&mut self, _event_loop: &ActiveEventLoop) {
        self.gfx = None;
        self.window = None;
        self.occluded = false;
    }

    fn exiting(&mut self, _event_loop: &ActiveEventLoop) {
        self.gfx = None;
        self.window = None;
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: winit::window::WindowId,
        event: WindowEvent,
    ) {
        if let Some(gfx) = self.gfx.as_mut() {
            handle_input(gfx, &event);
        }

        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => {
                if let Some(gfx) = self.gfx.as_mut() {
                    gfx.resize(size.width, size.height);
                }
                if size.width > 0 && size.height > 0 {
                    if let Some(window) = &self.window {
                        window.request_redraw();
                    }
                }
            }
            WindowEvent::Occluded(occluded) => {
                self.occluded = occluded;
                if !occluded {
                    if let Some(window) = &self.window {
                        window.request_redraw();
                    }
                }
            }
            WindowEvent::RedrawRequested => {
                self.draw_frame();
            }
            WindowEvent::Focused(focused) => {
                if focused {
                    if let Some(window) = &self.window {
                        window.request_redraw();
                    }
                } else if let Some(gfx) = self.gfx.as_mut() {
                    gfx.input_mut().clear();
                }
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        #[cfg(not(target_os = "windows"))]
        if let Some(window) = &self.window {
            window.request_redraw();
        }
    }
}
