use std::{sync::Mutex, time::Duration};

use crate::{bodies::Bodies, camera::Camera};

/// speed of causality c in meters/second
pub const C: f64 = 299792458.0;

pub struct Universe {
    pub bodies_mutex: Mutex<Bodies>,
    pub camera_mutex: Mutex<Camera>,
}

impl Universe {
    pub fn new() -> Self {
        Universe {
            bodies_mutex: Mutex::new(Bodies::new()),
            camera_mutex: Mutex::new(Camera::new()),
        }
    }

    pub fn run_tick(&self) {
        {
            let mut bodies = self.bodies_mutex.lock().unwrap();
            let full_tick_time = Duration::from_secs_f64(1.0 / bodies.tick_rate);
            let elapsed_time = bodies.tick();
            if full_tick_time > elapsed_time {
                spin_sleep::sleep(full_tick_time - elapsed_time);
            }
        }
    }
}
