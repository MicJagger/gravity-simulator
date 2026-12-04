use bytemuck::{Pod, Zeroable};
use glam::camera::rh::{proj, view};
use glam::{Mat4, Vec3};

use crate::camera::Camera;

#[repr(C)]
#[derive(Copy, Clone, Debug, Pod, Zeroable)]
pub struct Uniforms {
    pub mvp: [[f32; 4]; 4],
}

impl Uniforms {
    pub fn new(aspect_ratio: f32, fov: f32, camera: &Camera) -> Self {
        let view: Mat4 = view::look_to_mat4(Vec3::ZERO, Uniforms::get_view_vector(camera), Vec3::Z);
        let projection = proj::directx::perspective_infinite(fov.to_radians(), aspect_ratio, 0.1);
        let mvp = projection * view;
        Self {
            mvp: mvp.to_cols_array_2d(),
        }
    }

    fn get_view_vector(camera: &Camera) -> Vec3 {
        let theta = camera.rotation.0;
        let phi = camera.rotation.1;
        let dx = theta.to_radians().cos() * phi.to_radians().sin();
        let dy = theta.to_radians().sin() * phi.to_radians().sin();
        let dz = phi.to_radians().cos();
        Vec3::new(dx, dy, dz)
    }

    pub const fn uniform_buffer_size() -> usize {
        16
    }
}
