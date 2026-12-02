mod bodies;
mod camera;
mod state;
mod universe;
mod vertices;
mod window;

use std::{
    error::Error,
    sync::{Arc, Mutex},
    thread,
};

use crate::{universe::Universe, window::Window};

#[derive(PartialEq)]
pub enum StopReason {
    Running,
    Quit,
}

fn main() -> Result<(), Box<dyn Error>> {
    env_logger::init();
    let stop_signal = Arc::new(Mutex::new(StopReason::Running));
    let stop_signal_render_handle = Arc::clone(&stop_signal);
    let window_size = (800u32, 600u32);
    let mut window = Window::new(window_size);
    let universe = Arc::new(Universe::new());
    let universe_render_handle = Arc::clone(&universe);
    universe
        .bodies_mutex
        .lock()
        .unwrap()
        .load_bodies("bodies/solar-system.ndjson")?;
    let stop_signal_physics_handle = Arc::clone(&stop_signal);
    let universe_physics_handle = Arc::clone(&universe);
    let physics_thread =
        thread::spawn(move || physics_thread(stop_signal_physics_handle, universe_physics_handle));
    loop {
        if let Err(stop_code) = window.run_frame(&universe_render_handle) {
            *stop_signal_render_handle.lock().unwrap() = stop_code;
            break;
        }
    }
    let _ = physics_thread.join();
    Ok(())
}

fn physics_thread(stop_signal: Arc<Mutex<StopReason>>, universe: Arc<Universe>) {
    loop {
        universe.run_tick();
        if *stop_signal.lock().unwrap() != StopReason::Running {
            break;
        }
    }
}
