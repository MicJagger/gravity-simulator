use crate::universe;

pub struct Camera {
    /// x, y, z in meters
    pub position: (f64, f64, f64),
    /// in meters/second
    pub speed: f64,
    /// theta, phi, psi in degrees
    pub rotation: (f32, f32, f32),
    /// scalar from mouse displacement to degrees
    pub sensitivity: f32,
    pub fov: f32,
}

impl Camera {
    pub fn new() -> Self {
        Camera {
            position: (universe::C * -120.0, universe::C * 0.0, universe::C * 60.0),
            speed: universe::C * 64.0,
            rotation: (0.0, 90.0, 0.0),
            sensitivity: 1.0,
            fov: 75.0,
        }
    }
}
