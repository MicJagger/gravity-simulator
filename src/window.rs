use std::{
    sync::Arc,
    time::{Duration, Instant},
};

use sdl3::{EventPump, Sdl, event::Event, keyboard::Keycode};
use sdl3_sys::timer::SDL_GetTicksNS;
use wgpu::rwh::{HasDisplayHandle, HasWindowHandle};

use crate::{StopReason, input::Input, state::State, universe::Universe};

pub struct Window<'a> {
    _sdl_context: Sdl,
    window: sdl3::video::Window,
    size: (u32, u32),
    state: State<'a>,
    event_pump: EventPump,
    input: Input,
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
            size,
            state,
            event_pump,
            input: Input::new(),
        }
    }

    pub fn run_frame(&mut self, universe: &Arc<Universe>) -> Result<(), StopReason> {
        const FRAMETIME_TARGET: Duration = Duration::from_nanos(1_000_000_000u64 / 60);
        let start = Instant::now();
        self.handle_inputs(universe)?;
        let (uniforms, vertices) = universe.generate_render_data(self.size, 75.0);
        self.state.render(&uniforms, &vertices);
        let frame_time = Instant::now() - start;
        if FRAMETIME_TARGET > frame_time {
            spin_sleep::sleep(FRAMETIME_TARGET - frame_time);
        };
        Ok(())
    }

    pub fn handle_inputs(&mut self, universe: &Arc<Universe>) -> Result<(), StopReason> {
        let events: Vec<Event> = self.event_pump.poll_iter().collect();
        for event in &events {
            match event {
                Event::Quit { .. } => return Err(StopReason::Quit),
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
        let camera = &mut *universe.camera();
        let now_ns = unsafe { SDL_GetTicksNS() };
        self.input.process_inputs(events, now_ns, universe, camera);
        Ok(())
    }
}
