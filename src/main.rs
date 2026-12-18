mod bodies;
mod camera;
mod input;
mod state;
mod uniforms;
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
    let window_size = (800u32, 600u32);
    let mut window = Window::new(window_size);
    let universe = Arc::new(Universe::new());
    {
        let mut bodies = universe.bodies_mutex.lock().unwrap();
        bodies.load_bodies("bodies/solar-system.ndjson")?;
        bodies.set_radii_scalar_all(100.0);
        bodies.get_body("sol")?.set_radius_scalar(0.1);
    }
    let stop_signal_physics_handle = Arc::clone(&stop_signal);
    let universe_physics_handle = Arc::clone(&universe);
    let physics_thread =
        thread::spawn(move || physics_thread(stop_signal_physics_handle, universe_physics_handle));
    loop {
        if let Err(stop_code) = window.run_frame(&universe) {
            *stop_signal.lock().unwrap() = stop_code;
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
