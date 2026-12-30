use std::{
    collections::BTreeMap,
    error::Error,
    fs::File,
    io::BufReader,
    time::{Duration, Instant},
};

use ordered_hash_map::OrderedHashMap;
use serde::Deserialize;
use serde_json::Deserializer;

use crate::{
    camera::Camera,
    renderdata::{RenderData, Vertex},
    uniforms::Uniforms,
    universe::C,
};

/// gravitational constant G in (meters^3)/(kilograms*seconds^2)
const G: f64 = 6.6743015e-11;
/// scales values of the magnitude of the solar system to reasonable values for f32
const VISUAL_SCALAR: f64 = 1.0 / C;

/// used for inserting into Bodies
#[derive(Deserialize)]
pub struct Body {
    pub name: String,
    /// x, y, z in meters
    pub position: (f64, f64, f64),
    /// x, y, z in meters/second
    pub velocity: (f64, f64, f64),
    /// theta, phi, psi in degrees
    pub rotation: (f32, f32, f32),
    /// theta, phi, psi in degrees/second
    pub rotation_velocity: f32,
    /// in kilograms
    pub mass: f64,
    /// in meters
    pub polar_radius: f64,
    /// in meters
    pub equatorial_radius: f64,
    /// in watts
    pub luminosity: f64,
}

/// used for reading from Bodies and adjusting values
#[allow(dead_code)]
pub struct BodyRef<'a> {
    // settings from parent Bodies
    tick_rate: &'a f64,
    sub_tick_rate: &'a usize,
    time_scalar: &'a f64,
    gravity_scalar: &'a f64,
    radii_scalar_all: &'a f64,
    // body values
    name: &'a String,
    position: (&'a mut f64, &'a mut f64, &'a mut f64),
    velocity: (&'a mut f64, &'a mut f64, &'a mut f64),
    rotation: (&'a mut f32, &'a mut f32, &'a mut f32),
    rotation_velocity: &'a mut f32,
    mass: &'a mut f64,
    polar_radius: &'a mut f64,
    equatorial_radius: &'a mut f64,
    luminosity: &'a mut f64,
    // individual body settings
    radius_scalar: &'a mut f64,
    // body internal
    g_mass: &'a mut f64,
    polar_radius_scaled: &'a mut f32,
    equatorial_radius_scaled: &'a mut f32,
}

#[allow(dead_code)]
impl<'a> BodyRef<'a> {
    pub fn name(&self) -> &'a String {
        self.name
    }

    /// x, y, z in meters
    pub fn position(&self) -> (f64, f64, f64) {
        (*self.position.0, *self.position.1, *self.position.2)
    }

    /// x, y, z in meters
    pub fn set_position(&mut self, position: (f64, f64, f64)) {
        *self.position.0 = position.0;
        *self.position.1 = position.1;
        *self.position.2 = position.2;
    }

    /// x, y, z in meters/second
    pub fn velocity(&self) -> (f64, f64, f64) {
        (*self.velocity.0, *self.velocity.1, *self.velocity.2)
    }

    /// x, y, z in meters/second
    pub fn set_velocity(&mut self, velocity: (f64, f64, f64)) {
        *self.velocity.0 = velocity.0;
        *self.velocity.1 = velocity.1;
        *self.velocity.2 = velocity.2;
    }

    /// theta, phi, psi in degrees
    pub fn rotation(&self) -> (f32, f32, f32) {
        (*self.rotation.0, *self.rotation.1, *self.rotation.2)
    }

    /// theta, phi, psi in degrees
    pub fn set_rotation(&mut self, rotation: (f32, f32, f32)) {
        *self.rotation.0 = rotation.0;
        *self.rotation.1 = rotation.1;
        *self.rotation.2 = rotation.2;
    }

    /// psi in degrees/second
    pub fn rotation_velocity(&self) -> f32 {
        *self.rotation_velocity
    }

    /// psi in degrees/second
    pub fn set_rotation_velocity(&mut self, rotation_velocity: f32) {
        *self.rotation_velocity = rotation_velocity;
    }

    /// in kilograms
    pub fn mass(&self) -> f64 {
        *self.mass
    }

    /// in kilograms
    pub fn set_mass(&mut self, mass: f64) {
        *self.mass = mass;
        *self.g_mass = mass * G * self.gravity_scalar;
    }

    /// in meters
    pub fn polar_radius(&self) -> f64 {
        *self.polar_radius
    }

    /// in meters
    pub fn set_polar_radius(&mut self, polar_radius: f64) {
        *self.polar_radius = polar_radius;
        *self.polar_radius_scaled = self.scale_radius(polar_radius);
    }

    /// in meters
    pub fn equatorial_radius(&self) -> f64 {
        *self.equatorial_radius
    }

    /// in meters
    pub fn set_equatorial_radius(&mut self, equatorial_radius: f64) {
        *self.equatorial_radius = equatorial_radius;
        *self.equatorial_radius_scaled = self.scale_radius(equatorial_radius);
    }

    /// in watts
    pub fn luminosity(&self) -> f64 {
        *self.luminosity
    }

    /// in watts
    pub fn set_luminosity(&mut self, luminosity: f64) {
        *self.luminosity = luminosity;
    }

    /// scalar for individual visual radius
    pub fn radius_scalar(&self) -> f64 {
        *self.radius_scalar
    }

    pub fn set_radius_scalar(&mut self, radius_scalar: f64) {
        *self.radius_scalar = radius_scalar;
        *self.polar_radius_scaled = self.scale_radius(*self.polar_radius);
        *self.equatorial_radius_scaled = self.scale_radius(*self.equatorial_radius);
    }

    pub fn clone(&self) -> Body {
        Body {
            name: self.name.clone(),
            position: self.position(),
            velocity: self.velocity(),
            rotation: self.rotation(),
            rotation_velocity: self.rotation_velocity(),
            mass: self.mass(),
            polar_radius: self.polar_radius(),
            equatorial_radius: self.equatorial_radius(),
            luminosity: self.luminosity(),
        }
    }

    fn scale_radius(&self, radius: f64) -> f32 {
        (radius * *self.radius_scalar * self.radii_scalar_all * VISUAL_SCALAR) as f32
    }
}

#[derive(Default, Debug)]
pub struct Bodies {
    // all body settings
    pub tick_rate: f64,
    pub sub_tick_rate: usize,
    pub time_scalar: f64,
    gravity_scalar: f64,
    radii_scalar_all: f64,
    // body names + indices sorted
    indices_insertion_order: OrderedHashMap<String, usize>,
    indices_sorted: BTreeMap<String, usize>,
    // body real values
    names: Vec<String>,
    positions_x: Vec<f64>,
    positions_y: Vec<f64>,
    positions_z: Vec<f64>,
    vels_x: Vec<f64>,
    vels_y: Vec<f64>,
    vels_z: Vec<f64>,
    rots_theta: Vec<f32>,
    rots_phi: Vec<f32>,
    rots_psi: Vec<f32>,
    rot_vels_psi: Vec<f32>,
    masses: Vec<f64>,
    polar_radii: Vec<f64>,
    equatorial_radii: Vec<f64>,
    luminosities: Vec<f64>,
    // individual body settings
    radii_scalars: Vec<f64>,
    // body internal
    g_masses: Vec<f64>,
    polar_radii_scaled: Vec<f32>,
    equatorial_radii_scaled: Vec<f32>,
}

impl Bodies {
    pub fn new() -> Self {
        Bodies {
            tick_rate: 100.0,
            sub_tick_rate: 4,
            time_scalar: 86400.0,
            gravity_scalar: 1.0,
            radii_scalar_all: 1.0,
            ..Default::default()
        }
    }

    #[allow(dead_code)]
    pub fn gravity_scalar(&self) -> f64 {
        self.gravity_scalar
    }

    #[allow(dead_code)]
    pub fn set_gravity_scalar(&mut self, gravity_scalar: f64) {
        self.gravity_scalar = gravity_scalar;
        for (mass, g_mass) in itertools::izip!(&self.masses, &mut self.g_masses) {
            *g_mass = *mass * G * gravity_scalar;
        }
    }

    #[allow(dead_code)]
    pub fn radii_scalar_all(&self) -> f64 {
        self.radii_scalar_all
    }

    #[allow(dead_code)]
    pub fn set_radii_scalar_all(&mut self, radii_scalar_all: f64) {
        self.radii_scalar_all = radii_scalar_all;
        for (
            radius_scalar,
            polar_radius,
            polar_radius_scaled,
            equatorial_radius,
            equatorial_radius_scaled,
        ) in itertools::izip!(
            &self.radii_scalars,
            &self.polar_radii,
            &mut self.polar_radii_scaled,
            &self.equatorial_radii,
            &mut self.equatorial_radii_scaled
        ) {
            *polar_radius_scaled =
                (*polar_radius * radii_scalar_all * *radius_scalar * VISUAL_SCALAR) as f32;
            *equatorial_radius_scaled =
                (*equatorial_radius * radii_scalar_all * *radius_scalar * VISUAL_SCALAR) as f32;
        }
    }

    #[allow(dead_code)]
    pub fn bodies<'a>(&'a mut self) -> impl Iterator<Item = BodyRef<'a>> {
        itertools::izip!(
            &self.names,
            &mut self.positions_x,
            &mut self.positions_y,
            &mut self.positions_z,
            &mut self.vels_x,
            &mut self.vels_y,
            &mut self.vels_z,
            &mut self.rots_theta,
            &mut self.rots_phi,
            &mut self.rots_psi,
            &mut self.rot_vels_psi,
            &mut self.masses,
            &mut self.polar_radii,
            &mut self.equatorial_radii,
            &mut self.luminosities,
            &mut self.radii_scalars,
            &mut self.g_masses,
            &mut self.polar_radii_scaled,
            &mut self.equatorial_radii_scaled,
        )
        .map(|fields| BodyRef {
            tick_rate: &self.tick_rate,
            sub_tick_rate: &self.sub_tick_rate,
            time_scalar: &self.time_scalar,
            gravity_scalar: &self.gravity_scalar,
            radii_scalar_all: &self.radii_scalar_all,
            name: fields.0,
            position: (fields.1, fields.2, fields.3),
            velocity: (fields.4, fields.5, fields.6),
            rotation: (fields.7, fields.8, fields.9),
            rotation_velocity: fields.10,
            mass: fields.11,
            polar_radius: fields.12,
            equatorial_radius: fields.13,
            luminosity: fields.14,
            radius_scalar: fields.15,
            g_mass: fields.16,
            polar_radius_scaled: fields.17,
            equatorial_radius_scaled: fields.18,
        })
    }

    #[allow(dead_code)]
    pub fn sort_bodies_by_insertion(&mut self) {
        todo!()
    }

    #[allow(dead_code)]
    pub fn sort_bodies_by_name(&mut self) {
        todo!()
    }

    #[allow(dead_code)]
    pub fn get_body(&mut self, name: &str) -> Result<BodyRef<'_>, Box<dyn Error>> {
        let Some(index) = self.indices_insertion_order.get(name) else {
            return Err(format!("body by name {} not found", name).into());
        };
        Ok(self.get_body_by_index(*index))
    }

    fn get_body_by_index(&mut self, index: usize) -> BodyRef<'_> {
        BodyRef {
            tick_rate: &self.tick_rate,
            sub_tick_rate: &self.sub_tick_rate,
            time_scalar: &self.time_scalar,
            gravity_scalar: &self.gravity_scalar,
            radii_scalar_all: &self.radii_scalar_all,
            name: &self.names[index],
            position: (
                &mut self.positions_x[index],
                &mut self.positions_y[index],
                &mut self.positions_z[index],
            ),
            velocity: (
                &mut self.vels_x[index],
                &mut self.vels_y[index],
                &mut self.vels_z[index],
            ),
            rotation: (
                &mut self.rots_theta[index],
                &mut self.rots_phi[index],
                &mut self.rots_psi[index],
            ),
            rotation_velocity: &mut self.rot_vels_psi[index],
            mass: &mut self.masses[index],
            polar_radius: &mut self.polar_radii[index],
            equatorial_radius: &mut self.equatorial_radii[index],
            luminosity: &mut self.luminosities[index],
            g_mass: &mut self.g_masses[index],
            polar_radius_scaled: &mut self.polar_radii_scaled[index],
            equatorial_radius_scaled: &mut self.equatorial_radii_scaled[index],
            radius_scalar: &mut self.radii_scalars[index],
        }
    }

    pub fn load_bodies(&mut self, file_path: &str) -> Result<(), Box<dyn Error>> {
        let file = File::open(file_path)?;
        let reader = BufReader::new(file);
        let stream = Deserializer::from_reader(reader).into_iter::<Body>();
        for body in stream {
            self.add_body(body?)?;
        }
        Ok(())
    }

    pub fn add_body(&mut self, body: Body) -> Result<(), Box<dyn Error>> {
        if self.indices_insertion_order.contains_key(&body.name) {
            return Err(format!("body by name {} already in universe", body.name).into());
        };
        self.indices_insertion_order
            .insert(body.name.clone(), self.names.len());
        self.indices_sorted
            .insert(body.name.clone(), self.names.len());
        self.names.push(body.name);
        self.positions_x.push(body.position.0);
        self.positions_y.push(body.position.1);
        self.positions_z.push(body.position.2);
        self.vels_x.push(body.velocity.0);
        self.vels_y.push(body.velocity.1);
        self.vels_z.push(body.velocity.2);
        self.rots_theta.push(body.rotation.0);
        self.rots_phi.push(body.rotation.1);
        self.rots_psi.push(body.rotation.2);
        self.rot_vels_psi.push(body.rotation_velocity);
        self.masses.push(body.mass);
        self.polar_radii.push(body.polar_radius);
        self.equatorial_radii.push(body.equatorial_radius);
        self.luminosities.push(body.luminosity);
        self.radii_scalars.push(1.0);
        self.g_masses.push(body.mass * G * self.gravity_scalar);
        self.polar_radii_scaled
            .push((body.polar_radius * self.radii_scalar_all * VISUAL_SCALAR) as f32);
        self.equatorial_radii_scaled
            .push((body.equatorial_radius * self.radii_scalar_all * VISUAL_SCALAR) as f32);
        Ok(())
    }

    #[allow(dead_code)]
    pub fn remove_body(&mut self, name: &str) -> Result<(), Box<dyn Error>> {
        let Some(index) = self.indices_insertion_order.get(name) else {
            return Err(format!("body by name {} not found", name).into());
        };
        let index: usize = *index;
        self.indices_insertion_order.remove(name);
        self.indices_sorted.remove(name);
        if index == self.names.len() - 1 {
            self.names.pop();
            self.positions_x.pop();
            self.positions_y.pop();
            self.positions_z.pop();
            self.vels_x.pop();
            self.vels_y.pop();
            self.vels_z.pop();
            self.rots_theta.pop();
            self.rots_phi.pop();
            self.rots_psi.pop();
            self.rot_vels_psi.pop();
            self.masses.pop();
            self.polar_radii.pop();
            self.equatorial_radii.pop();
            self.luminosities.pop();
            self.radii_scalars.pop();
            self.g_masses.pop();
            self.polar_radii_scaled.pop();
            self.equatorial_radii_scaled.pop();
            return Ok(());
        }
        const UNRCHBL: &str = "this should be unreachable";
        self.names[index] = self.names.pop().expect(UNRCHBL);
        self.positions_x[index] = self.positions_x.pop().expect(UNRCHBL);
        self.positions_y[index] = self.positions_y.pop().expect(UNRCHBL);
        self.positions_z[index] = self.positions_z.pop().expect(UNRCHBL);
        self.vels_x[index] = self.vels_x.pop().expect(UNRCHBL);
        self.vels_y[index] = self.vels_y.pop().expect(UNRCHBL);
        self.vels_z[index] = self.vels_z.pop().expect(UNRCHBL);
        self.rots_theta[index] = self.rots_theta.pop().expect(UNRCHBL);
        self.rots_phi[index] = self.rots_phi.pop().expect(UNRCHBL);
        self.rots_psi[index] = self.rots_psi.pop().expect(UNRCHBL);
        self.rot_vels_psi[index] = self.rot_vels_psi.pop().expect(UNRCHBL);
        self.masses[index] = self.masses.pop().expect(UNRCHBL);
        self.polar_radii[index] = self.polar_radii.pop().expect(UNRCHBL);
        self.equatorial_radii[index] = self.equatorial_radii.pop().expect(UNRCHBL);
        self.luminosities[index] = self.luminosities.pop().expect(UNRCHBL);
        self.radii_scalars[index] = self.radii_scalars.pop().expect(UNRCHBL);
        self.g_masses[index] = self.g_masses.pop().expect(UNRCHBL);
        self.polar_radii_scaled[index] = self.polar_radii_scaled.pop().expect(UNRCHBL);
        self.equatorial_radii_scaled[index] = self.equatorial_radii_scaled.pop().expect(UNRCHBL);
        Ok(())
    }

    #[allow(dead_code)]
    pub fn clear_bodies(&mut self) {
        self.indices_insertion_order.clear();
        self.indices_sorted.clear();
        self.names.clear();
        self.positions_x.clear();
        self.positions_y.clear();
        self.positions_z.clear();
        self.vels_x.clear();
        self.vels_y.clear();
        self.vels_z.clear();
        self.rots_theta.clear();
        self.rots_phi.clear();
        self.rots_psi.clear();
        self.rot_vels_psi.clear();
        self.masses.clear();
        self.polar_radii.clear();
        self.equatorial_radii.clear();
        self.luminosities.clear();
        self.radii_scalars.clear();
        self.g_masses.clear();
        self.polar_radii_scaled.clear();
        self.equatorial_radii_scaled.clear();
    }

    pub fn tick(&mut self) -> Duration {
        let start = Instant::now();
        let time_span = self.time_scalar / self.tick_rate / self.sub_tick_rate as f64;
        for _ in 0..self.sub_tick_rate {
            self.exert_gravity(time_span);
            self.update_positions(time_span);
        }
        Instant::now() - start
    }

    fn exert_gravity(&mut self, time_elapsed: f64) {
        let mut positions_x = self.positions_x.as_slice();
        let mut positions_y = self.positions_y.as_slice();
        let mut positions_z = self.positions_z.as_slice();
        let mut vels_x = self.vels_x.as_mut_slice();
        let mut vels_y = self.vels_y.as_mut_slice();
        let mut vels_z = self.vels_z.as_mut_slice();
        let mut g_masses = self.g_masses.as_slice();
        while let (
            Some((x1, rem_x)),
            Some((y1, rem_y)),
            Some((z1, rem_z)),
            Some((vx1, rem_vx)),
            Some((vy1, rem_vy)),
            Some((vz1, rem_vz)),
            Some((g_mass1, rem_g_mass)),
        ) = (
            positions_x.split_first(),
            positions_y.split_first(),
            positions_z.split_first(),
            vels_x.split_first_mut(),
            vels_y.split_first_mut(),
            vels_z.split_first_mut(),
            g_masses.split_first(),
        ) {
            for (x2, y2, z2, vx2, vy2, vz2, g_mass2) in itertools::izip!(
                rem_x,
                rem_y,
                rem_z,
                rem_vx.iter_mut(),
                rem_vy.iter_mut(),
                rem_vz.iter_mut(),
                rem_g_mass
            ) {
                let r_squared = (x2 - x1).powi(2) + (y2 - y1).powi(2) + (z2 - z1).powi(2);
                let r_reciprocal = 1.0 / r_squared.sqrt().powi(3);
                *vx1 += g_mass2 * (x2 - x1) * r_reciprocal * time_elapsed;
                *vy1 += g_mass2 * (y2 - y1) * r_reciprocal * time_elapsed;
                *vz1 += g_mass2 * (z2 - z1) * r_reciprocal * time_elapsed;
                *vx2 += g_mass1 * (x1 - x2) * r_reciprocal * time_elapsed;
                *vy2 += g_mass1 * (y1 - y2) * r_reciprocal * time_elapsed;
                *vz2 += g_mass1 * (z1 - z2) * r_reciprocal * time_elapsed;
            }
            positions_x = rem_x;
            positions_y = rem_y;
            positions_z = rem_z;
            vels_x = rem_vx;
            vels_y = rem_vy;
            vels_z = rem_vz;
            g_masses = rem_g_mass;
        }
    }

    fn update_positions(&mut self, time_elapsed: f64) {
        for (x, y, z, vx, vy, vz) in itertools::izip!(
            &mut self.positions_x,
            &mut self.positions_y,
            &mut self.positions_z,
            &self.vels_x,
            &self.vels_y,
            &self.vels_z
        ) {
            *x += *vx * time_elapsed;
            *y += *vy * time_elapsed;
            *z += *vz * time_elapsed;
        }
        for (psi, vpsi) in itertools::izip!(&mut self.rots_psi, &self.rot_vels_psi) {
            *psi = ((*vpsi * time_elapsed as f32) + *psi) % 360.0;
        }
    }

    pub fn generate_vertices(&self, camera: &Camera, window_size: (u32, u32)) -> RenderData {
        let aspect_ratio = (window_size.0 as f32) / (window_size.1 as f32);
        let uniforms = Uniforms::new(aspect_ratio, camera.fov, camera);
        let mut render_data = RenderData::new(uniforms);
        // TODO: decide on a good preallocation amount
        render_data.vertices = Vec::with_capacity(self.names.len());
        for (body_number, (x, y, z, polar_radius, equatorial_radius)) in itertools::izip!(
            &self.positions_x,
            &self.positions_y,
            &self.positions_z,
            &self.polar_radii_scaled,
            &self.equatorial_radii_scaled
        )
        .enumerate()
        {
            // TODO: add VISUAL_SCALAR precalculating to camera position, rewrite this expression to (a * b) + c
            let center_x = (VISUAL_SCALAR * (x - camera.position.0)) as f32;
            let center_y = (VISUAL_SCALAR * (y - camera.position.1)) as f32;
            let center_z = (VISUAL_SCALAR * (z - camera.position.2)) as f32;
            // TODO: actually use pre-constructed spheres/ellipsoids and offset instead of generating them every time
            const STACK_COUNT: usize = 4; //32;
            const SECTOR_COUNT: usize = 8; //64;
            const STACK_ANGLE: f32 = 180.0 / (STACK_COUNT + 1) as f32;
            const SECTOR_ANGLE: f32 = 360.0 / SECTOR_COUNT as f32;
            const BODY_VERTEX_COUNT: usize = 1 + (STACK_COUNT * SECTOR_COUNT) + 1;
            let top_vertex = Vertex {
                position: [center_x, center_y, center_z + polar_radius],
                color: [1.0, 1.0, 1.0],
                uv: [0.0, 0.0],
            };
            render_data.vertices.push(top_vertex);
            let bottom_vertex = Vertex {
                position: [center_x, center_y, center_z - polar_radius],
                color: [1.0, 1.0, 1.0],
                uv: [0.0, 0.0],
            };
            for i in 1..=STACK_COUNT {
                let phi = (i as f32 * STACK_ANGLE).to_radians();
                let z_height = polar_radius * phi.cos();
                let radius = equatorial_radius * phi.sin();
                for j in 0..SECTOR_COUNT {
                    let theta = (j as f32 * SECTOR_ANGLE).to_radians();
                    let mut vertex = bottom_vertex.clone();
                    vertex.position = [
                        center_x + (radius * theta.cos()),
                        center_y + (radius * theta.sin()),
                        center_z + z_height,
                    ];
                    render_data.vertices.push(vertex);
                }
            }
            render_data.vertices.push(bottom_vertex);
            let body_start_index = body_number * BODY_VERTEX_COUNT;
            for i in 1..=SECTOR_COUNT {
                render_data.indices.push([
                    (body_start_index) as u32,
                    (body_start_index + i) as u32,
                    (body_start_index + (i % SECTOR_COUNT + 1)) as u32,
                ]);
            }
            for i in 0..(STACK_COUNT - 1) {
                let starting_index = body_start_index + SECTOR_COUNT * i + 1;
                for j in 0..SECTOR_COUNT {
                    render_data.indices.push([
                        (starting_index + ((j + 1) % SECTOR_COUNT)) as u32,
                        (starting_index + j) as u32,
                        (starting_index + j + SECTOR_COUNT) as u32,
                    ]);
                    render_data.indices.push([
                        (starting_index + ((j + 1) % SECTOR_COUNT)) as u32,
                        (starting_index + j + SECTOR_COUNT) as u32,
                        (starting_index + ((j + 1) % SECTOR_COUNT) + SECTOR_COUNT) as u32,
                    ]);
                }
            }
            for i in 0..SECTOR_COUNT {
                let starting_index = body_start_index + BODY_VERTEX_COUNT - 1 - SECTOR_COUNT;
                render_data.indices.push([
                    (starting_index + i) as u32,
                    (starting_index + SECTOR_COUNT) as u32,
                    (starting_index + ((i + 1) % SECTOR_COUNT)) as u32,
                ]);
            }
        }
        render_data
    }
}
