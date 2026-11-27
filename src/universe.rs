use std::sync::Mutex;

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
}
