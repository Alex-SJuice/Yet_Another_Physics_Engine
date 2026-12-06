use crate::objects::{Circle, RigidConvexBody, Collidable, Object, WorldBoundary};
use crate::simulation::Simulation;
use raylib::prelude::*;
use raylib::core::math::Vector2 as Vector2rl;
use raylib::consts::{MouseButton, KeyboardKey};
use na::Vector2;


pub trait ObjectDraw {
	fn draw_Circle(&mut self, window: &Window, object: &Circle);
	fn draw_rigidconvexbody(&mut self, window: &Window, object: &RigidConvexBody);

	fn draw_simulation(&mut self, simulation: &Simulation);
}

impl<T: RaylibDraw> ObjectDraw for T {
	fn draw_Circle(&mut self, window: &Window, object: &Circle) {
		let position = window.simulation_to_screen(object.get_position());
		let shape = window.scale().scale(object.get_radius());
		self.draw_ellipse(
			position.x as i32, 
			position.y as i32, 
			shape.x, 
			shape.y, 
			object.color);
	}
	fn draw_rigidconvexbody(&mut self, window: &Window, object: &RigidConvexBody) {
		for i in 0..object.get_vertices().len() {
			let v1 = window.simulation_to_screen(object.get_vertices()[i].clone() + object.get_position());
			let v2 = window.simulation_to_screen(object.get_vertices().get(i + 1).unwrap_or(&object.get_vertices()[0]).clone() + object.get_position());
			self.draw_triangle(na_to_rl(window.simulation_to_screen(object.get_position())), na_to_rl(v1), na_to_rl(v2), object.color);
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
				for object in simulation.get_objects() {
					match object {
						Object::Circle(point_mass) => {
							self.draw_Circle(simulation.window(), &point_mass);
						}, 
						Object::RigidConvexBody(rigid_body) => {
							self.draw_rigidconvexbody(simulation.window(), &rigid_body);
						}, 
					}
				}
			},
			WorldBoundary::Box { bottom_left, dimensions } => {
				let position = simulation.window().simulation_to_screen(*bottom_left);
				let dimensions = simulation.window().scale().component_mul(dimensions);
				self.draw_rectangle(
					position.x as i32,
					(position.y - dimensions.y) as i32,
					dimensions.x as i32,
					dimensions.y as i32, 
					Color::BLACK);
				for object in simulation.get_objects() {
					match object {
						Object::Circle(point_mass) => {
							self.draw_Circle(simulation.window(), &point_mass);
						}, 
						Object::RigidConvexBody(rigid_body) => {
							self.draw_rigidconvexbody(simulation.window(), &rigid_body);
						}, 
					}
				}
			},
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
		self.window.component_div(&self.scale)
	}
	pub fn simulation_to_screen(&self, position: Vector2<f32>) -> Vector2<f32> {
		let mut pos = position; 
		pos.x -= self.position.x;
		pos.y -= self.position.y;
		pos.x *= self.window.x / self.scale.x;
		pos.y *= self.window.y / self.scale.y;
		pos.y *= -1.0;
		pos
	}

	pub fn screen_to_simulation(&self, position: Vector2<f32>) -> Vector2<f32> {
		let mut pos = position; 
		pos.y *= -1.0;
		pos.x /= self.window.x / self.scale.x;
		pos.y /= self.window.y / self.scale.y;
		pos.x += self.position.x;
		pos.y += self.position.y;
		pos
	}
}

fn na_to_rl(vector: Vector2<f32>) -> Vector2rl {
	Vector2rl::new(vector.x, vector.y)
}