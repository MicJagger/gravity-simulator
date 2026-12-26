use std::{
    sync::{Arc, Mutex},
    time::Instant,
};

use sdl3::{EventPump, Sdl, event::Event, keyboard::Keycode};
use wgpu::rwh::{HasDisplayHandle, HasWindowHandle};

use crate::{StopReason, state::State};

pub struct Window<'a> {
    _sdl_context: Sdl,
    window: sdl3::video::Window,
    _size: (u32, u32),
    event_pump: EventPump,
    state: Arc<Mutex<State<'a>>>,
}

impl<'a> Window<'a> {
    pub fn new(size: (u32, u32)) -> Window<'a> {
        let sdl_context = sdl3::init().unwrap();
        let video_subsystem = sdl_context.video().unwrap();
        let window = video_subsystem
            .window("gravity-simulator", size.0, size.1)
            .position_centered()
            .metal_view()
            .build()
            .unwrap();
        let raw_display_handle = window.display_handle().unwrap().as_raw();
        let raw_window_handle = window.window_handle().unwrap().as_raw();
        let state = pollster::block_on(State::new(raw_display_handle, raw_window_handle, size));
        let event_pump = sdl_context.event_pump().unwrap();
        Window {
            _sdl_context: sdl_context,
            window,
            _size: size,
            event_pump,
            state: Arc::new(Mutex::new(state)),
        }
    }

    pub fn state(&self) -> Arc<Mutex<State<'a>>> {
        Arc::clone(&self.state)
    }

    pub fn await_inputs(&mut self) -> Result<Vec<(Event, Instant)>, StopReason> {
        let event = self.event_pump.wait_event();
        let events: Vec<(Event, Instant)> = std::iter::once(event)
            .chain(self.event_pump.poll_iter())
            .map(|x| (x, Instant::now()))
            .collect();
        let error = self.handle_inputs(&events);
        if error != StopReason::Running {
            return Err(error);
        }
        Ok(events)
    }

    fn handle_inputs(&mut self, events: &[(Event, Instant)]) -> StopReason {
        for (event, _) in events {
            match event {
                Event::Quit { .. } => return StopReason::Quit,
                Event::KeyDown {
                    keycode: Some(Keycode::Escape),
                    ..
                } => unsafe {
                    sdl3_sys::mouse::SDL_SetWindowRelativeMouseMode(self.window.raw(), false);
                },
                Event::MouseButtonDown { .. } => unsafe {
                    sdl3_sys::mouse::SDL_SetWindowRelativeMouseMode(self.window.raw(), true);
                },
                _ => (),
            }
        }
        StopReason::Running
    }
}
