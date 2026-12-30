use bytemuck::{Pod, Zeroable};

use crate::uniforms::Uniforms;

#[repr(C)]
#[derive(Copy, Clone, Debug, Default, Pod, Zeroable)]
pub struct Vertex {
    pub position: [f32; 3],
    pub color: [f32; 3],
    pub uv: [f32; 2],
}

pub struct RenderData {
    pub uniforms: Uniforms,
    pub vertices: Vec<Vertex>,
    pub indices: Vec<[u32; 3]>,
}

impl RenderData {
    pub fn new(uniforms: Uniforms) -> Self {
        RenderData {
            uniforms,
            vertices: Vec::new(),
            indices: Vec::new(),
        }
    }

    pub fn vertex_layout() -> wgpu::VertexBufferLayout<'static> {
        wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<Vertex>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &[
                wgpu::VertexAttribute {
                    shader_location: 0,
                    offset: 0,
                    format: wgpu::VertexFormat::Float32x3,
                },
                wgpu::VertexAttribute {
                    shader_location: 1,
                    offset: std::mem::size_of::<[f32; 3]>() as wgpu::BufferAddress,
                    format: wgpu::VertexFormat::Float32x3,
                },
                wgpu::VertexAttribute {
                    shader_location: 2,
                    offset: (std::mem::size_of::<[f32; 3]>() * 2) as wgpu::BufferAddress,
                    format: wgpu::VertexFormat::Float32x2,
                },
            ],
        }
    }
}
