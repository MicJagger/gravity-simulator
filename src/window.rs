use std::{
    sync::Arc,
    time::{Duration, Instant},
};

use sdl3::{EventPump, event::Event};

use crate::{StopReason, state::State, universe::Universe};

pub struct Window<'a> {
    size: (u32, u32),
    event_pump: EventPump,
    state: State<'a>,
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
        let state = pollster::block_on(State::new(window, size));
        let event_pump = sdl_context.event_pump().unwrap();
        Window {
            size,
            event_pump,
            state,
        }
    }

    pub fn run_frame(&mut self, universe: &Arc<Universe>) -> Result<(), StopReason> {
        const FRAMETIME_TARGET: Duration = Duration::from_nanos(1_000_000_000u64 / 60);
        let start = Instant::now();
        self.handle_input(universe)?;
        let (uniforms, vertices) = universe.generate_vertices(self.size, 75.0);
        self.state.render(&uniforms, &vertices);
        let frame_time = Instant::now() - start;
        if FRAMETIME_TARGET > frame_time {
            spin_sleep::sleep(FRAMETIME_TARGET - frame_time);
        };
        Ok(())
    }

    fn handle_input(&mut self, universe: &Arc<Universe>) -> Result<(), StopReason> {
        for event in self.event_pump.poll_iter() {
            match event {
                Event::Quit { .. } => return Err(StopReason::Quit),
                Event::KeyDown { .. } | Event::KeyUp { .. } => (),
                _ => {}
            }
        }
        Ok(())
    }
}
