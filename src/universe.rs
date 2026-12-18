use std::{
    sync::{Mutex, MutexGuard},
    time::Duration,
};

use crate::{bodies::Bodies, camera::Camera, uniforms::Uniforms, vertices::Vertices};

/// speed of causality c in meters/second
pub const C: f64 = 299792458.0;

pub struct Universe {
    pub bodies_mutex: Mutex<Bodies>,
    camera_mutex: Mutex<Camera>,
}

impl Universe {
    pub fn new() -> Self {
        Universe {
            bodies_mutex: Mutex::new(Bodies::new()),
            camera_mutex: Mutex::new(Camera::new()),
        }
    }

    pub fn camera(&self) -> MutexGuard<'_, Camera> {
        self.camera_mutex.lock().unwrap()
    }

    pub fn generate_render_data(&self, window_size: (u32, u32), fov: f32) -> (Uniforms, Vertices) {
        let camera = self.camera_mutex.lock().unwrap();
        self.bodies_mutex
            .lock()
            .unwrap()
            .generate_vertices(&camera, window_size, fov)
    }

    pub fn run_tick(&self) {
        let (full_tick_time, elapsed_time) = {
            let mut bodies = self.bodies_mutex.lock().unwrap();
            (
                Duration::from_secs_f64(1.0 / bodies.tick_rate),
                bodies.tick(),
            )
        };
        if full_tick_time > elapsed_time {
            spin_sleep::sleep(full_tick_time - elapsed_time);
        }
    }
}
