use std::{
    sync::{Mutex, MutexGuard},
    time::{Duration, Instant},
};

use crate::{bodies::Bodies, camera::Camera, uniforms::Uniforms, vertices::Vertices};

/// speed of causality c in meters/second
pub const C: f64 = 299792458.0;

pub struct Universe {
    bodies_mutex: Mutex<Bodies>,
    camera_mutex: Mutex<Camera>,
}

impl Universe {
    pub fn new() -> Self {
        Universe {
            bodies_mutex: Mutex::new(Bodies::new()),
            camera_mutex: Mutex::new(Camera::new()),
        }
    }

    pub fn bodies(&self) -> MutexGuard<'_, Bodies> {
        self.bodies_mutex.lock().unwrap()
    }

    pub fn camera(&self) -> MutexGuard<'_, Camera> {
        self.camera_mutex.lock().unwrap()
    }

    pub fn generate_render_data(&self, window_size: (u32, u32)) -> (Uniforms, Vertices) {
        let camera = self.camera_mutex.lock().unwrap();
        self.bodies_mutex
            .lock()
            .unwrap()
            .generate_vertices(&camera, window_size)
    }

    pub fn run_tick(&self, loop_start_time: Instant) {
        let full_tick_time = {
            let mut bodies = self.bodies_mutex.lock().unwrap();
            bodies.tick();
            Duration::from_secs_f64(1.0 / bodies.tick_rate)
        };
        let loop_elapsed_time = Instant::now().duration_since(loop_start_time);
        if full_tick_time > loop_elapsed_time {
            spin_sleep::sleep(full_tick_time - loop_elapsed_time);
        }
    }
}
