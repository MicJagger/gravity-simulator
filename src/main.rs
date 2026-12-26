mod bodies;
mod camera;
mod inputhandler;
mod state;
mod uniforms;
mod universe;
mod vertices;
mod window;

use std::{
    error::Error,
    sync::{Arc, Mutex},
    thread,
    time::{Duration, Instant},
};

use crate::{inputhandler::InputHandler, state::State, universe::Universe, window::Window};

#[derive(PartialEq)]
pub enum StopReason {
    Running,
    Quit,
}

fn main() -> Result<(), Box<dyn Error>> {
    env_logger::init();
    let stop_signal = Arc::new(Mutex::new(StopReason::Running));
    let window_size = (800u32, 600u32);
    let (mut window, state) = Window::new(window_size);
    let state = Arc::new(Mutex::new(state));
    let input_handler = Arc::new(Mutex::new(InputHandler::new()));
    let universe = Arc::new(Universe::new());
    let stop_signal_render_handle = Arc::clone(&stop_signal);
    let universe_render_handle = Arc::clone(&universe);
    let render_thread = thread::spawn(move || {
        render_thread(stop_signal_render_handle, universe_render_handle, state)
    });
    {
        let mut bodies = universe.bodies();
        bodies.load_bodies("bodies/solar-system.ndjson")?;
        bodies.set_radii_scalar_all(100.0);
        bodies.get_body("sol")?.set_radius_scalar(0.1);
    }
    let stop_signal_physics_handle = Arc::clone(&stop_signal);
    let universe_physics_handle = Arc::clone(&universe);
    let input_handler_physics_handle = Arc::clone(&input_handler);
    let physics_thread = thread::spawn(move || {
        physics_thread(
            stop_signal_physics_handle,
            universe_physics_handle,
            input_handler_physics_handle,
        )
    });
    loop {
        match window.await_inputs() {
            Ok(events) => input_handler.lock().unwrap().intake_inputs(&events),
            Err(stop_reason) => {
                if stop_reason != StopReason::Running {
                    *stop_signal.lock().unwrap() = stop_reason;
                    break;
                }
            }
        }
    }
    let _ = physics_thread.join();
    let _ = render_thread.join();
    Ok(())
}

fn physics_thread(
    stop_signal: Arc<Mutex<StopReason>>,
    universe: Arc<Universe>,
    input_handler: Arc<Mutex<InputHandler>>,
) {
    loop {
        let start = Instant::now();
        if *stop_signal.lock().unwrap() != StopReason::Running {
            break;
        }
        input_handler.lock().unwrap().process_inputs(&universe);
        universe.run_tick(start);
    }
}

fn render_thread(
    stop_signal: Arc<Mutex<StopReason>>,
    universe: Arc<Universe>,
    state: Arc<Mutex<State>>,
) {
    const FRAMETIME_TARGET: Duration = Duration::from_nanos(1_000_000_000u64 / 60);
    let state = state.lock().unwrap();
    loop {
        let start = Instant::now();
        let (uniforms, vertices) = universe.generate_render_data((800, 600));
        if *stop_signal.lock().unwrap() != StopReason::Running {
            break;
        }
        state.render(&uniforms, &vertices);
        let frame_time = Instant::now() - start;
        if FRAMETIME_TARGET > frame_time {
            spin_sleep::sleep(FRAMETIME_TARGET - frame_time);
        };
    }
}
