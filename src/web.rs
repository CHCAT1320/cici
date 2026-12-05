use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use wasm_bindgen::JsValue;
use wasm_bindgen_futures::spawn_local;
use web_time::Instant;
use winit::dpi::LogicalSize;
use winit::event::{Event, WindowEvent};
use winit::event_loop::{ControlFlow, EventLoop};
use winit::platform::web::EventLoopExtWebSys;
use winit::window::{Fullscreen, Window};

use crate::config::Config;
use crate::events::handle_input;
use crate::graphics::Graphics;

fn log(message: &str) {
    web_sys::console::error_1(&JsValue::from_str(message));
}

pub fn run<F>(update: F)
where
    F: FnMut() + 'static,
{
    run_with(Config::default(), update);
}

pub fn run_with<F>(config: Config, mut update: F)
where
    F: FnMut() + 'static,
{
    run_impl(config, move |gfx| {
        let _guard = crate::api::enter(gfx);
        crate::coroutine::run();
        update();
    });
}

pub fn run_graphics<F>(update: F)
where
    F: FnMut(&mut Graphics) + 'static,
{
    run_graphics_with(Config::default(), update);
}

pub fn run_graphics_with<F>(config: Config, update: F)
where
    F: FnMut(&mut Graphics) + 'static,
{
    run_impl(config, update);
}

fn run_impl<F>(config: Config, update: F)
where
    F: FnMut(&mut Graphics) + 'static,
{
    console_error_panic_hook::set_once();

    let event_loop = match EventLoop::<()>::new() {
        Ok(event_loop) => event_loop,
        Err(err) => {
            log(&format!("[cici] failed to create the event loop: {err}"));
            return;
        }
    };
    event_loop.set_control_flow(ControlFlow::Wait);

    let proxy = event_loop.create_proxy();
    let gfx: Rc<RefCell<Option<Graphics>>> = Rc::new(RefCell::new(None));
    let window_slot: Rc<RefCell<Option<Arc<Window>>>> = Rc::new(RefCell::new(None));
    let update = Rc::new(RefCell::new(update));
    let config = Rc::new(config);

    let start = Instant::now();
    let mut last = start;
    let mut started = false;

    #[allow(deprecated)]
    event_loop.spawn(move |event, event_loop| match event {
        Event::Resumed => {
            if started {
                return;
            }
            started = true;

            let attributes = Window::default_attributes()
                .with_title(config.title.clone())
                .with_inner_size(LogicalSize::new(config.width, config.height))
                .with_resizable(config.resizable);
            let attributes = if config.fullscreen {
                attributes.with_fullscreen(Some(Fullscreen::Borderless(None)))
            } else {
                attributes
            };

            let window = match event_loop.create_window(attributes) {
                Ok(window) => Arc::new(window),
                Err(err) => {
                    log(&format!("[cici] failed to create a window: {err}"));
                    event_loop.exit();
                    return;
                }
            };

            *window_slot.borrow_mut() = Some(window.clone());

            let gfx_slot = gfx.clone();
            let init_window = window.clone();
            let init_config = (*config).clone();
            let failed_proxy = proxy.clone();
            spawn_local(async move {
                match Graphics::new(init_window.clone(), init_config).await {
                    Ok(graphics) => {
                        *gfx_slot.borrow_mut() = Some(graphics);
                        init_window.request_redraw();
                    }
                    Err(err) => {
                        log(&format!("[cici] failed to initialize the renderer: {err}"));
                        let _ = failed_proxy.send_event(());
                    }
                }
            });
        }
        Event::UserEvent(()) => {
            event_loop.exit();
        }
        Event::WindowEvent { event, .. } => {
            if let Some(graphics) = gfx.borrow_mut().as_mut() {
                handle_input(graphics, &event);
            }

            match event {
                WindowEvent::CloseRequested => event_loop.exit(),
                WindowEvent::Resized(size) => {
                    if let Some(graphics) = gfx.borrow_mut().as_mut() {
                        graphics.resize(size.width, size.height);
                    }
                }
                WindowEvent::RedrawRequested => {
                    let mut slot = gfx.borrow_mut();
                    if let Some(graphics) = slot.as_mut() {
                        let now = Instant::now();
                        let mut dt = (now - last).as_secs_f32();
                        if !dt.is_finite() || dt < 0.0 {
                            dt = 0.0;
                        }
                        dt = dt.min(0.25);
                        last = now;
                        let elapsed = (now - start).as_secs_f32();

                        graphics.begin_frame(dt, elapsed);
                        {
                            let mut update = update.borrow_mut();
                            update(graphics);
                        }
                        if let Err(err) = graphics.present() {
                            log(&format!("[cici] render error: {err}"));
                        }
                        if graphics.quit_requested() {
                            event_loop.exit();
                        }
                    }

                    if let Some(window) = window_slot.borrow().as_ref() {
                        window.request_redraw();
                    }
                }
                _ => {}
            }
        }
        _ => {}
    });
}

pub fn run_state<S, F>(state: S, update: F)
where
    S: 'static,
    F: FnMut(&mut S) + 'static,
{
    run_state_with(Config::default(), state, update);
}

pub fn run_state_with<S, F>(config: Config, state: S, mut update: F)
where
    S: 'static,
    F: FnMut(&mut S) + 'static,
{
    let mut state = state;
    run_with(config, move || update(&mut state));
}

pub fn run_state_graphics<S, F>(state: S, update: F)
where
    S: 'static,
    F: FnMut(&mut S, &mut Graphics) + 'static,
{
    run_state_graphics_with(Config::default(), state, update);
}

pub fn run_state_graphics_with<S, F>(config: Config, state: S, mut update: F)
where
    S: 'static,
    F: FnMut(&mut S, &mut Graphics) + 'static,
{
    let mut state = state;
    run_graphics_with(config, move |gfx| update(&mut state, gfx));
}
