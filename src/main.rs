mod bodies;
mod camera;
mod state;
mod universe;
mod vertices;
mod window;

use std::{
    error::Error,
    sync::Arc,
    time::{Duration, Instant},
};

use crate::{universe::Universe, window::Window};

#[derive(PartialEq)]
pub enum StopReason {
    Quit,
}

fn main() -> Result<(), Box<dyn Error>> {
    env_logger::init();
    let window_size = (800u32, 600u32);
    let mut window = Window::new(window_size);
    let universe = Arc::new(Universe::new());
    let universe_handle = &Arc::clone(&universe);
    {
        let mut bodies = universe.bodies_mutex.lock().unwrap();
        bodies.load_bodies("bodies/solar-system.ndjson")?;
        // let bodyref = bodies.get_body("sol")?;
        // println!("{:e}", bodyref.mass());
    }
    loop {
        if window.run_frame(universe_handle).is_err() {
            break;
        }
    }
    Ok(())
}
