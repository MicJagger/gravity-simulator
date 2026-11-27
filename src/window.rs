use std::{
    sync::Arc,
    time::{Duration, Instant},
};

use sdl3::{EventPump, event::Event};

use crate::{StopReason, state::State, universe::Universe, vertices::Vertices};

pub struct Window<'a> {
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
        Window { event_pump, state }
    }

    pub fn run_frame(&mut self, universe: &Arc<Universe>) -> Result<(), StopReason> {
        const FRAMETIME_TARGET: i64 = 1_000_000_000i64 / 60;
        let start = Instant::now();
        self.handle_input(universe)?;
        let vertices = Vertices::new();
        self.render(&vertices);
        let end = Instant::now();
        let frame_time = (end - start).as_nanos() as i64;
        if FRAMETIME_TARGET - frame_time >= 0 {
            spin_sleep::sleep(Duration::new(0, (FRAMETIME_TARGET - frame_time) as u32));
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

    pub fn render(&mut self, vertices: &Vertices) {
        self.state.render(vertices);
    }
}
