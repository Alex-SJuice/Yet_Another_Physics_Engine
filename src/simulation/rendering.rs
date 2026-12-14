use crate::objects::{Object, Shape, WorldBoundary};
use crate::simulation::Simulation;
use raylib::prelude::*;
use raylib::core::math::Vector2 as Vector2rl;
use raylib::consts::{MouseButton, KeyboardKey};
use na::{Vector2, Rotation2};
use std::f32::consts::FRAC_PI_2;


pub trait ObjectDraw {
	fn draw_vector(&mut self, window: &Window, position: Vector2<f32>, vector: Vector2<f32>, width: f32, scale: f32);
	fn draw_object(&mut self, window: &Window, object: &Object);
	fn draw_simulation(&mut self, simulation: &Simulation);
}

impl<T: RaylibDraw> ObjectDraw for T {
	fn draw_vector(&mut self, window: &Window, position: Vector2<f32>, vector: Vector2<f32>, width: f32, scale: f32) {
		self.draw_triangle(
			na_to_rl(window.simulation_to_screen(position + (Rotation2::new(FRAC_PI_2) * vector.normalize()).scale(width / 2.0))),
			na_to_rl(window.simulation_to_screen(position - (Rotation2::new(FRAC_PI_2) * vector.normalize()).scale(width / 2.0))),
			na_to_rl(window.simulation_to_screen(position + vector.normalize().scale(vector.magnitude() * scale - 2.0) + (Rotation2::new(FRAC_PI_2) * vector.normalize()).scale(width / 2.0))),
			Color::RED);
		self.draw_triangle(
			na_to_rl(window.simulation_to_screen(position + vector.normalize().scale(vector.magnitude() * scale - 2.0) - (Rotation2::new(FRAC_PI_2) * vector.normalize()).scale(width / 2.0))),
			na_to_rl(window.simulation_to_screen(position + vector.normalize().scale(vector.magnitude() * scale - 2.0) + (Rotation2::new(FRAC_PI_2) * vector.normalize()).scale(width / 2.0))),
			na_to_rl(window.simulation_to_screen(position - (Rotation2::new(FRAC_PI_2) * vector.normalize()).scale(width / 2.0))),
			Color::RED);
		self.draw_triangle(
			na_to_rl(window.simulation_to_screen(position + vector.normalize().scale(vector.magnitude()* scale - 2.0) + (Rotation2::new(FRAC_PI_2) * vector.normalize()).scale(width / 2.0 + 1.5))),
			na_to_rl(window.simulation_to_screen(position + vector.normalize().scale(vector.magnitude()* scale - 2.0) - (Rotation2::new(FRAC_PI_2) * vector.normalize()).scale(width / 2.0 + 1.5))),
			na_to_rl(window.simulation_to_screen(position + vector.scale(scale))),
			Color::RED);
	}
	fn draw_object(&mut self, window: &Window, object: &Object) {
		match object.shape() {
			Shape::Circle{ radius } => {
				let position = window.simulation_to_screen(object.position().linear);
				let shape = window.scale().scale(*radius);
				self.draw_ellipse(
					position.x as i32, 
					position.y as i32, 
					shape.x, 
					shape.y, 
					object.color());
				//self.draw_vector(window, object.position().linear, object.velocity().linear, 1.5, 0.5);
			},
			Shape::ConvexPolygon{ vertices } => {
				let points: Vec<Vector2rl> = vertices.iter().map(|p| na_to_rl(window.simulation_to_screen(*p + object.position().linear))).collect();
				self.draw_triangle_fan(points.as_slice(), object.color());
				//self.draw_vector(window, object.position().linear, object.velocity().linear, 1.5, 0.5);
			}
		}
	}

	fn draw_simulation(&mut self, simulation: &Simulation) {
		match simulation.get_constraint() {
			WorldBoundary::Circle { center, radius } => {
				let position = simulation.window().simulation_to_screen(*center);
				let radius = simulation.window().scale().scale(*radius);
				self.draw_ellipse(
					position.x as i32,
					position.y as i32, 
					radius.x, 
					radius.y,
					Color::BLACK);
			},
			WorldBoundary::Box { bottom_left, dimensions, .. } => {
				let position = simulation.window().simulation_to_screen(*bottom_left);
				let dimensions = simulation.window().scale().component_mul(dimensions);
				self.draw_rectangle(
					position.x as i32,
					(position.y - dimensions.y) as i32,
					dimensions.x as i32,
					dimensions.y as i32, 
					Color::BLACK);
			},
			WorldBoundary::None => {
				self.clear_background(Color::BLACK); // This is like, a really bad way to do this. Dingus
			}
		}
		for object in simulation.get_objects() {
			self.draw_object(simulation.window(), &object);
		}
	}
}

pub struct Handles {
	handle: RaylibHandle,
	thread: RaylibThread,
}

impl Handles {
	pub fn new(handle: RaylibHandle, thread: RaylibThread) -> Handles {
		Handles{
			handle,
			thread,
		}
	}

	pub fn begin_drawing<'a>(&'a mut self) -> RaylibDrawHandle<'a> {
		self.handle.begin_drawing(&self.thread)
	}

	pub fn window_should_close(&self) -> bool {
		self.handle.window_should_close()
	}

	pub fn get_mouse_position(&self) -> Vector2<f32> {
		Vector2::<f32>::new(self.handle.get_mouse_x() as f32, self.handle.get_mouse_y() as f32)
	}

	pub fn get_mouse_delta(&self) -> Vector2<f32> {
		Vector2::<f32>::new(self.handle.get_mouse_delta().x, self.handle.get_mouse_delta().x)
	}

	pub fn is_mouse_pressed(&self, button: MouseButton) -> bool {
		self.handle.is_mouse_button_pressed(button)
	}

	pub fn is_mouse_down(&self, button: MouseButton) -> bool {
		self.handle.is_mouse_button_down(button)
	}

	pub fn is_key_pressed(&self, key: KeyboardKey) -> bool {
		self.handle.is_key_pressed(key)
	}
	pub fn is_key_down(&self, key: KeyboardKey) -> bool {
		self.handle.is_key_down(key)
	}
}

pub struct Window {
	position: Vector2<f32>,	// Simulation space coordinate of the window's top left corner
	scale: Vector2<f32>,		// Size of the window in the simulation
	window: Vector2<f32>,		// Size of the window on screen
}

impl Window {
	pub fn new(
		position: Vector2<f32>,
		scale: Vector2<f32>,
		window: Vector2<f32>
		) -> Window {
		Window {
			position,
			scale,
			window,
		}
	}

	pub fn scale(&self) -> Vector2<f32> {
		self.scale
	}
	pub fn simulation_to_screen(&self, position: Vector2<f32>) -> Vector2<f32> {
		let mut pos = position; 
		pos.x -= self.position.x;
		pos.y -= self.position.y;
		pos.x *= self.scale.x;
		pos.y *= self.scale.y;
		pos.y *= -1.0;
		pos
	}

	pub fn screen_to_simulation(&self, position: Vector2<f32>) -> Vector2<f32> {
		let mut pos = position; 
		pos.y *= -1.0;
		pos.x /= self.scale.x;
		pos.y /= self.scale.y;
		pos.x += self.position.x;
		pos.y += self.position.y;
		pos
	}
}

fn na_to_rl(vector: Vector2<f32>) -> Vector2rl {
	Vector2rl::new(vector.x, vector.y)
}