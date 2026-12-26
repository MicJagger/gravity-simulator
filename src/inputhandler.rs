use std::{collections::HashMap, sync::Arc, time::Instant};

use sdl3::{
    event::Event,
    keyboard::Keycode,
    mouse::{MouseButton, MouseWheelDirection},
};

use crate::{camera::Camera, universe::Universe};

pub struct InputHandler {
    events: Vec<(Event, Instant)>,
    key_bindings: HashMap<Keycode, Action>,
    mouse_button_bindings: HashMap<MouseButton, Action>,
    mouse_wheel_bindings: HashMap<MouseWheel, Action>,
    relative_mouse: bool,
    held_movement: (f32, f32, f32),
    held_movement_last_time: Instant,
}

impl InputHandler {
    pub fn new() -> InputHandler {
        let (key_bindings, mouse_button_bindings, mouse_wheel_bindings) =
            InputHandler::get_default_bindings();
        InputHandler {
            events: Vec::new(),
            key_bindings,
            mouse_button_bindings,
            mouse_wheel_bindings,
            relative_mouse: false,
            held_movement: (0.0, 0.0, 0.0),
            held_movement_last_time: Instant::now(),
        }
    }

    pub fn intake_inputs(&mut self, events: &[(Event, Instant)]) {
        self.events.extend_from_slice(events);
    }

    pub fn process_inputs(&mut self, universe: &Arc<Universe>) {
        let camera = &mut *universe.camera();
        let events = std::mem::take(&mut self.events);
        for event in &events {
            match event.0 {
                Event::KeyDown { .. } => self.handle_key_down(event, universe, camera),
                Event::KeyUp { .. } => self.handle_key_up(event, universe, camera),
                Event::MouseButtonDown { .. } => self.handle_mouse_down(event, universe, camera),
                Event::MouseButtonUp { .. } => self.handle_mouse_up(event, universe, camera),
                Event::MouseWheel { .. } => self.handle_mouse_wheel(event, universe, camera),
                Event::MouseMotion { .. } => self.handle_mouse_motion(event, universe, camera),
                _ => (),
            }
        }
        self.apply_current_movement(camera, Instant::now());
    }

    fn handle_key_down(
        &mut self,
        event: &(Event, Instant),
        universe: &Arc<Universe>,
        camera: &mut Camera,
    ) {
        let Event::KeyDown {
            keycode, repeat, ..
        } = &event.0
        else {
            unreachable!();
        };
        if *repeat {
            return;
        }
        if let Some(action) = self.key_to_action(keycode) {
            self.process_action(action, Press::Down, event.1, universe, camera);
        }
    }

    fn handle_key_up(
        &mut self,
        event: &(Event, Instant),
        universe: &Arc<Universe>,
        camera: &mut Camera,
    ) {
        let Event::KeyUp {
            keycode, repeat, ..
        } = &event.0
        else {
            unreachable!();
        };
        if *repeat {
            return;
        }
        if keycode.is_some_and(|x| x == Keycode::Escape) {
            self.relative_mouse = false;
        }
        if let Some(action) = self.key_to_action(keycode) {
            self.process_action(action, Press::Up, event.1, universe, camera);
        }
    }

    fn handle_mouse_down(
        &mut self,
        event: &(Event, Instant),
        universe: &Arc<Universe>,
        camera: &mut Camera,
    ) {
        let Event::MouseButtonDown { mouse_btn, .. } = &event.0 else {
            unreachable!();
        };
        self.relative_mouse = true;
        if let Some(action) = self.mouse_button_to_action(mouse_btn) {
            self.process_action(action, Press::Down, event.1, universe, camera);
        }
    }

    fn handle_mouse_up(
        &mut self,
        event: &(Event, Instant),
        universe: &Arc<Universe>,
        camera: &mut Camera,
    ) {
        let Event::MouseButtonUp { mouse_btn, .. } = &event.0 else {
            unreachable!();
        };
        if let Some(action) = self.mouse_button_to_action(mouse_btn) {
            self.process_action(action, Press::Up, event.1, universe, camera);
        }
    }

    fn handle_mouse_wheel(
        &mut self,
        event: &(Event, Instant),
        universe: &Arc<Universe>,
        camera: &mut Camera,
    ) {
        let Event::MouseWheel {
            direction,
            integer_x,
            integer_y,
            ..
        } = &event.0
        else {
            unreachable!();
        };
        let actions = self.mouse_wheel_to_action(direction, integer_x, integer_y);
        for action in actions {
            self.process_action(action, Press::Neither, event.1, universe, camera);
        }
    }

    fn handle_mouse_motion(
        &mut self,
        event: &(Event, Instant),
        universe: &Arc<Universe>,
        camera: &mut Camera,
    ) {
        let Event::MouseMotion { xrel, yrel, .. } = &event.0 else {
            unreachable!();
        };
        self.process_action(
            Action::Look {
                horizontal: *xrel,
                vertical: *yrel,
                spin: 0.0,
            },
            Press::Neither,
            event.1,
            universe,
            camera,
        );
    }

    // handling actions

    fn process_action(
        &mut self,
        action: Action,
        press: Press,
        timestamp: Instant,
        universe: &Arc<Universe>,
        camera: &mut Camera,
    ) {
        match action {
            Action::Move {
                forward: _,
                left: _,
                up: _,
            } => self.process_movement(action, press, timestamp, universe, camera),
            Action::Look {
                horizontal: _,
                vertical: _,
                spin: _,
            } => self.process_look(action, press, timestamp, universe, camera),
            Action::SpeedUp => camera.speed *= 2.0,
            Action::SpeedDown => camera.speed /= 2.0,
        }
    }

    fn process_movement(
        &mut self,
        action: Action,
        press: Press,
        timestamp: Instant,
        _universe: &Arc<Universe>,
        camera: &mut Camera,
    ) {
        self.apply_current_movement(camera, timestamp);
        let (curr_forward, curr_left, curr_up) = &mut self.held_movement;
        let Action::Move { forward, left, up } = action else {
            unreachable!();
        };
        match press {
            Press::Down => {
                *curr_forward = round_to_zero(*curr_forward + forward);
                *curr_left = round_to_zero(*curr_left + left);
                *curr_up = round_to_zero(*curr_up + up);
            }
            Press::Up => {
                *curr_forward = round_to_zero(*curr_forward - forward);
                *curr_left = round_to_zero(*curr_left - left);
                *curr_up = round_to_zero(*curr_up - up);
            }
            Press::Neither => (),
        }
    }

    fn process_look(
        &mut self,
        action: Action,
        _press: Press,
        _timestamp: Instant,
        _universe: &Arc<Universe>,
        camera: &mut Camera,
    ) {
        let Action::Look {
            horizontal,
            vertical,
            spin,
        } = action
        else {
            unreachable!();
        };
        if !self.relative_mouse {
            return;
        }
        let (mut theta, mut phi, mut psi) = camera.rotation;
        theta += -horizontal * camera.sensitivity;
        let phi_unlocked = vertical * camera.sensitivity + phi;
        phi = phi_unlocked.clamp(0.0, 180.0);
        phi += vertical * camera.sensitivity;
        psi += spin * 0.0;
        camera.rotation = (theta, phi, psi);
    }

    fn apply_current_movement(&mut self, camera: &mut Camera, timestamp_new: Instant) {
        let dt = timestamp_new
            .saturating_duration_since(self.held_movement_last_time)
            .as_nanos() as f64
            / 1_000_000_000.0;
        self.held_movement_last_time = timestamp_new;
        let (curr_forward, curr_left, curr_up) = &self.held_movement;
        let magnitude = (curr_forward.powi(2) + curr_left.powi(2) + curr_up.powi(2)).sqrt();
        if magnitude == 0.0 {
            return;
        }
        let (forward_unit, left_unit, up_unit) = (
            (curr_forward / magnitude) as f64,
            (curr_left / magnitude) as f64,
            (curr_up / magnitude) as f64,
        );
        let theta_radians = camera.rotation.0.to_radians() as f64;
        camera.position.0 += forward_unit * theta_radians.cos() * camera.speed * dt;
        camera.position.0 += left_unit * -theta_radians.sin() * camera.speed * dt;
        camera.position.1 += forward_unit * theta_radians.sin() * camera.speed * dt;
        camera.position.1 += left_unit * theta_radians.cos() * camera.speed * dt;
        camera.position.2 += up_unit * camera.speed * dt;
    }

    // helper lookups / conversions

    fn key_to_action(&self, keycode: &Option<Keycode>) -> Option<Action> {
        if let Some(keycode) = keycode {
            self.key_bindings
                .get(keycode)
                .map(|action| (*action).clone())
        } else {
            None
        }
    }

    fn mouse_button_to_action(&self, mouse_button: &MouseButton) -> Option<Action> {
        self.mouse_button_bindings
            .get(mouse_button)
            .map(|action| (*action).clone())
    }

    fn mouse_wheel_to_action(
        &self,
        mouse_wheel_direction: &MouseWheelDirection,
        integer_x: &i32,
        integer_y: &i32,
    ) -> Vec<Action> {
        let (clicks_x, clicks_y) = match mouse_wheel_direction {
            MouseWheelDirection::Normal => (*integer_x, *integer_y),
            MouseWheelDirection::Flipped => (*integer_x * -1, *integer_y * -1),
            _ => (0, 0),
        };
        let mut actions: Vec<Action> = Vec::new();
        if clicks_x > 0 {
            self.append_actions(&mut actions, MouseWheel::Right, clicks_x as usize);
        } else if clicks_x < 0 {
            self.append_actions(&mut actions, MouseWheel::Left, -clicks_x as usize);
        }
        if clicks_y > 0 {
            self.append_actions(&mut actions, MouseWheel::Up, clicks_y as usize);
        } else if clicks_y < 0 {
            self.append_actions(&mut actions, MouseWheel::Down, -clicks_y as usize);
        }
        actions
    }

    fn append_actions(&self, actions: &mut Vec<Action>, direction: MouseWheel, clicks: usize) {
        let action_x = self
            .mouse_wheel_bindings
            .get(&direction)
            .map(|action| (*action).clone());
        if let Some(action_x) = action_x {
            for _ in 0..clicks {
                actions.push(action_x.clone());
            }
        }
    }

    fn get_default_bindings() -> (
        HashMap<Keycode, Action>,
        HashMap<MouseButton, Action>,
        HashMap<MouseWheel, Action>,
    ) {
        let key_bindings: HashMap<Keycode, Action> = HashMap::from([
            (
                Keycode::W,
                Action::Move {
                    forward: 1.0,
                    left: 0.0,
                    up: 0.0,
                },
            ),
            (
                Keycode::S,
                Action::Move {
                    forward: -1.0,
                    left: 0.0,
                    up: 0.0,
                },
            ),
            (
                Keycode::A,
                Action::Move {
                    forward: 0.0,
                    left: 1.0,
                    up: 0.0,
                },
            ),
            (
                Keycode::D,
                Action::Move {
                    forward: 0.0,
                    left: -1.0,
                    up: 0.0,
                },
            ),
            (
                Keycode::Space,
                Action::Move {
                    forward: 0.0,
                    left: 0.0,
                    up: 1.0,
                },
            ),
            (
                Keycode::LCtrl,
                Action::Move {
                    forward: 0.0,
                    left: 0.0,
                    up: -1.0,
                },
            ),
        ]);
        let mouse_button_bindings: HashMap<MouseButton, Action> = HashMap::from([]);
        let mouse_scroll_bindings: HashMap<MouseWheel, Action> = HashMap::from([
            (MouseWheel::Up, Action::SpeedUp),
            (MouseWheel::Down, Action::SpeedDown),
        ]);
        (key_bindings, mouse_button_bindings, mouse_scroll_bindings)
    }
}

#[derive(Clone)]
enum Action {
    Move {
        forward: f32,
        left: f32,
        up: f32,
    },
    Look {
        horizontal: f32,
        vertical: f32,
        spin: f32,
    },
    SpeedUp,
    SpeedDown,
}

#[derive(Eq, PartialEq)]
enum Press {
    Down,
    Up,
    Neither,
}

#[derive(Eq, Hash, PartialEq)]
enum MouseWheel {
    Up,
    Down,
    Left,
    Right,
}

fn round_to_zero(value: f32) -> f32 {
    const TOLERANCE: f32 = 0.00001;
    if value.abs() <= TOLERANCE { 0.0 } else { value }
}
