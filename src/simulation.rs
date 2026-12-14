pub mod rendering;

use std::time::{Instant, Duration};
use rendering::{Window, Handles};
use crate::objects::{Object, WorldBoundary, ObjectFactory, Shape};
use crate::maths::Pose;
use na::Vector2;
use raylib::consts::KeyboardKey;


pub struct TimeManager {
	frame_time: Instant,
	delta: Duration,
}

impl TimeManager {
	pub fn initialize() -> TimeManager {
		TimeManager {
			frame_time: Instant::now(),
			delta: Duration::ZERO,
		}
	}

	pub fn delta(&self) -> Duration {
		self.delta
	}

	pub fn update(&mut self) {
		self.delta = self.frame_time.elapsed();
        self.frame_time = Instant::now();
	}
}

pub struct Simulation {
	window: Window,
	time_manager: TimeManager,
	objects: Vec<Object>,
	constraint: WorldBoundary,
}
 
impl Simulation {

	pub fn update(&mut self, handle: &Handles) {
		let substeps = 32;
		self.time_manager.update();
		let delta = self.time_manager.delta().as_secs_f32() / substeps as f32;
		for _ in 0..substeps {
			self.apply_gravity(Vector2::<f32>::new(0.0, -9.8), delta);
			self.apply_move(handle);
			self.solve_collisions();
			self.apply_constraint();
			self.update_dynamics(delta);
		}
	}

	pub fn update_dynamics(&mut self, delta: f32) {
		for object in &mut self.objects {
			object.update_dynamics(delta);
		}
	}

	pub fn apply_gravity(&mut self, gravity: Vector2<f32>, delta: f32) {
		for object in &mut self.objects {
			let mass = object.mass();
			object.apply_force(Pose::new(gravity.scale(mass), 0.0), delta);
		}
	}

	pub fn apply_constraint(&mut self) {
		for object in &mut self.objects {
			self.constraint.apply_boundary(object);
		}
	}

	pub fn apply_move(&mut self, handle: &Handles) {
		self.objects[0].set_velocity(Pose::new(
			Vector2::new(
				if handle.is_key_down(KeyboardKey::KEY_A) { -30.0 } else if handle.is_key_down(KeyboardKey::KEY_D) { 30.0 } else { 0.0 }, 
				if handle.is_key_down(KeyboardKey::KEY_S) { -30.0 } else if handle.is_key_down(KeyboardKey::KEY_W) { 30.0 } else { 0.0 }),
				if handle.is_key_down(KeyboardKey::KEY_E) { -10.0 } else if handle.is_key_down(KeyboardKey::KEY_Q) { 10.0 } else { 0.0 }));
		
	}

	pub fn solve_collisions(&mut self) {
		if self.objects.len() < 2 { return; }
		for a in 0..self.objects.len() - 1 {
			for b in a + 1..self.objects.len() {
				if Object::is_colliding(&self.objects[a], &self.objects[b]) {
					let (left, right) = self.objects.split_at_mut(a + 1);
					Object::resolve_collision(&mut left[a], &mut right[b - a - 1]);
				}
			}
		}
	}

	pub fn new(window: Window, constraint: WorldBoundary, object_size: f32) -> Simulation {
		Simulation {
			window,
			time_manager: TimeManager::initialize(),
			objects: Vec::new(),
			constraint,
		}
	}

	
	pub fn get_objects<'a>(&'a self) -> &'a Vec<Object> {
		&self.objects
	}
	pub fn get_objects_mut<'a>(&'a mut self) -> &'a mut Vec<Object> {
		&mut self.objects
	}

	pub fn add_object(&mut self, object: Object) {
		self.objects.push(object);

	}

	pub fn set_constraint(&mut self, constraint: WorldBoundary) {
		self.constraint = constraint;
	}

	pub fn get_constraint<'a>(&'a self) -> &'a WorldBoundary {
		&self.constraint
	}

	pub fn window<'a>(&'a self) -> &'a Window {
		&self.window
	}
}


pub struct SimulationBuilder<'a> {
	name: &'a str,
	position: Vector2<f32>,	// Simulation space coordinate of the window's top left corner
	scale: Vector2<f32>,		// Size of the window in the simulation
	window: Vector2<f32>,	// Size of the window on screen
	constraint: WorldBoundary,
}

pub fn initialize<'a>() -> SimulationBuilder<'a> {
	SimulationBuilder {
		name: "",
		position: Vector2::zeros(),
		scale: Vector2::zeros(),
		window: Vector2::zeros(),
		constraint: WorldBoundary::None,
	}	
}

impl<'a> SimulationBuilder<'a> {
	pub fn title(mut self, name: &'a str) -> Self{
		self.name = name;
		return self;
	}

	pub fn window_position(mut self, x: f32, y: f32) -> Self {
		self.position = Vector2::new(x, y);
		return self;
	}

	pub fn window_scale(mut self, x: f32, y: f32) -> Self {
		self.scale = Vector2::new(x, y);
		return self;
	}

	pub fn window_size(mut self, x: i32, y: i32) -> Self {
		self.window = Vector2::new(x as f32, y as f32);
		return self;
	}

	pub fn circle_boundary(mut self, center: Vector2<f32>, radius: f32) -> Self {
		self.constraint = WorldBoundary::Circle{ center, radius, };
		return self;
	}

	pub fn box_boundary(mut self, bottom_left: Vector2<f32>, dimensions: Vector2<f32>) -> Self {
		let mut boxes = Vec::new();
		boxes.push(ObjectFactory::new()
			.position(Pose::new(Vector2::new(bottom_left.x - 1.0, bottom_left.y + dimensions.y / 2.0), 0.0))
			.is_static()
			.shape(Shape::ConvexPolygon{ vertices: vec![Vector2::new(-1.0, 0.0), Vector2::new(1.0, -dimensions.y / 2.0), Vector2::new(1.0, dimensions.y / 2.0)]})
			.build());
		boxes.push(ObjectFactory::new()
			.position(Pose::new(Vector2::new(bottom_left.x + dimensions.x + 1.0, bottom_left.y + dimensions.y / 2.0), 0.0))
			.is_static()
			.shape(Shape::ConvexPolygon{ vertices: vec![Vector2::new(1.0, 0.0), Vector2::new(-1.0, dimensions.y / 2.0), Vector2::new(-1.0, -dimensions.y / 2.0)]})
			.build());
		boxes.push(ObjectFactory::new()
			.position(Pose::new(Vector2::new(bottom_left.x + dimensions.x / 2.0, bottom_left.y - 1.0), 0.0))
			.is_static()
			.shape(Shape::ConvexPolygon{ vertices: vec![Vector2::new(0.0, -1.0), Vector2::new(dimensions.x / 2.0, 1.0), Vector2::new(-dimensions.x / 2.0, 1.0)]})
			.build());
		boxes.push(ObjectFactory::new()
			.position(Pose::new(Vector2::new(bottom_left.x + dimensions.x / 2.0, bottom_left.y + dimensions.y + 1.0), 0.0))
			.is_static()
			.shape(Shape::ConvexPolygon{ vertices: vec![Vector2::new(0.0, 1.0), Vector2::new(-dimensions.x / 2.0, -1.0), Vector2::new(dimensions.x / 2.0, -1.0)]})
			.build());
		self.constraint = WorldBoundary::Box{ bottom_left, dimensions, boxes };
		return self;
	}

	pub fn no_boundary(mut self) -> Self {
		self.constraint = WorldBoundary::None;
		return self;
	}

	pub fn build(self) -> (Handles, Simulation) {
		let (handle, thread) = raylib::init()
			.size(self.window.x as i32, self.window.y as i32)
			.title(self.name)
			.msaa_4x()
			.vsync()
			.build();
		(
			Handles::new(
				handle,
				thread,
			),
			Simulation::new(
				Window::new(
					self.position,
					self.scale,
					self.window,
				),
				self.constraint,
				2.0
			)
		)
	}
}
