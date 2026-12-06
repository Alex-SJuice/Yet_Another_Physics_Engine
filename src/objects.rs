use na::Vector2;
use raylib::core::color::Color;
use std::f32::consts::PI;
use rand::prelude::*;

pub trait Collidable {
    fn update_position(&mut self, delta: f32);
    fn apply_force(&mut self, force: Vector2<f32>);

    fn update_angle(&mut self, delta: f32);
    fn apply_torque(&mut self, torque: f32);

    fn get_position(&self) -> Vector2<f32>;
    fn set_position(&mut self, position: Vector2<f32>);
    fn get_mass(&self) -> f32;
    fn get_moment_of_inertia(&self) -> f32;
}

pub fn resolve_collision(a: &mut Object, b: &mut Object) {
    match (a, b) {
        (Object::Circle(object_a), Object::Circle(object_b)) => {
            let collision_axis = object_a.get_position() - object_b.get_position();
            let delta = object_a.get_radius() + object_b.get_radius() - collision_axis.magnitude();
            let mass_total = object_a.get_mass() + object_b.get_mass();
            if collision_axis.magnitude() == 0.0 {
                let old = object_a.get_position();
                object_a.set_position(old + Vector2::new(1.0, 0.0).scale(object_b.get_mass() / mass_total * delta));
                let old = object_b.get_position();
                object_b.set_position(old - Vector2::new(1.0, 0.0).scale(object_a.get_mass() / mass_total * delta));
            } else {
                let old = object_a.get_position();
                object_a.set_position(old + collision_axis.normalize().scale(object_b.get_mass() / mass_total * delta));
                let old = object_b.get_position();
                object_b.set_position(old - collision_axis.normalize().scale(object_a.get_mass() / mass_total * delta));
            }
        },
        (Object::RigidConvexBody(object_a), Object::RigidConvexBody(object_b)) => {
            let mut delta = f32::MAX;
            let mut collision_axis = Vector2::<f32>::zeros();
            let mut from_a = false;

            for i in 0..object_b.get_normals().len() {
                let normal = object_b.get_normals()[i];
                let mut b_min = f32::MAX;
                let mut b_max = f32::MIN;
                for j in 0..object_b.get_vertices().len() {
                    let dot = normal.dot(&(object_b.get_vertices()[j] + object_b.get_position()));
                    if dot < b_min { b_min = dot; }
                    if dot > b_max { b_max = dot; }
                }
                let mut a_min = f32::MAX;
                let mut a_max = f32::MIN;
                for j in 0..object_a.get_vertices().len() {
                    let dot = normal.dot(&(object_a.get_vertices()[j] + object_a.get_position()));
                    if dot < a_min { a_min = dot; }
                    if dot > a_max { a_max = dot; }
                }

                let d1 = b_max - a_min;
                let d2 = a_max - b_min;
                if d1 < 0.0 {
                    continue;
                } 
                if d2 < 0.0 {
                    continue;
                }
                if d1 < d2 {
                    if d1 < delta {
                        delta = d1;
                        collision_axis = normal;
                        from_a = true;
                    }
                } else {
                    if d2 < delta {
                        delta = d2;
                        collision_axis = normal;
                        from_a = false;
                    }
                }
            }
            for i in 0..object_a.get_normals().len() {
                let normal = object_a.get_normals()[i];
                let mut b_min = f32::MAX;
                let mut b_max = f32::MIN;
                for j in 0..object_b.get_vertices().len() {
                    let dot = normal.dot(&(object_b.get_vertices()[j] + object_b.get_position()));
                    if dot < b_min { b_min = dot; }
                    if dot > b_max { b_max = dot; }
                }
                let mut a_min = f32::MAX;
                let mut a_max = f32::MIN;
                for j in 0..object_a.get_vertices().len() {
                    let dot = normal.dot(&(object_a.get_vertices()[j] + object_a.get_position()));
                    if dot < a_min { a_min = dot; }
                    if dot > a_max { a_max = dot; }
                }
                let d1 = b_max - a_min;
                let d2 = a_max - b_min;
                if d1 <= 0.0 {
                    continue;
                } 
                if d2 <= 0.0 {
                    continue;
                }
                if d1 < d2 {
                    if d1 < delta {
                        delta = d1;
                        collision_axis = normal;
                        from_a = true;
                    }
                } else {
                    if d2 < delta {
                        delta = d2;
                        collision_axis = normal;
                        from_a = false;
                    }
                }
            }

            if delta == f32::MAX { println!("{delta}"); return;}
            let mass_total = object_a.get_mass() + object_b.get_mass();
            let old = object_a.get_position();
            if !from_a {
                object_a.set_position(old - collision_axis.normalize().scale(object_b.get_mass() / mass_total * delta));
            } else {
                object_a.set_position(old + collision_axis.normalize().scale(object_b.get_mass() / mass_total * delta));
            }
            let old = object_b.get_position();
            if !from_a {
                object_b.set_position(old + collision_axis.normalize().scale(object_a.get_mass() / mass_total * delta));
            } else {
                object_b.set_position(old - collision_axis.normalize().scale(object_a.get_mass() / mass_total * delta));
            }
        },
        (Object::RigidConvexBody(object_b), Object::Circle(object_a)) |
        (Object::Circle(object_a), Object::RigidConvexBody(object_b)) => {
            let mut delta = f32::MIN;
            let mut collision_axis = Vector2::<f32>::zeros();
            for i in 0..object_b.get_vertices().len() {
                let b_to_a = object_a.get_position() - object_b.get_normals()[i].scale(object_a.get_radius()) - object_b.get_vertices()[i] - object_b.get_position();
                let dot = b_to_a.dot(&object_b.get_normals()[i]);
                if dot > delta {
                    delta = dot;
                    collision_axis = object_b.get_normals()[i];
                }
                
            }
            let mass_total = object_a.get_mass() + object_b.get_mass();
            let old = object_a.get_position();
            object_a.set_position(old - collision_axis.normalize().scale(object_b.get_mass() / mass_total * delta));
            let old = object_b.get_position();
            object_b.set_position(old + collision_axis.normalize().scale(object_a.get_mass() / mass_total * delta));
        }
    }
}

// Not Used
pub fn is_colliding(a: &Object, b: &Object) -> bool {
    match (a, b) {
        (Object::Circle(object_a), Object::Circle(object_b)) => {
            let collision_axis = object_a.get_position() - object_b.get_position();
            collision_axis.magnitude() < object_a.get_radius() + object_b.get_radius()
        },
        (Object::RigidConvexBody(object_a), Object::RigidConvexBody(object_b)) => {
            for i in 0..object_b.get_normals().len() {
                let normal = object_b.get_normals()[i];
                let mut b_min = f32::MAX;
                let mut b_max = f32::MIN;
                for j in 0..object_b.get_vertices().len() {
                    let dot = normal.dot(&(object_b.get_vertices()[j] + object_b.get_position()));
                    if dot < b_min { b_min = dot; }
                    if dot > b_max { b_max = dot; }
                }
                let mut a_min = f32::MAX;
                let mut a_max = f32::MIN;
                for j in 0..object_a.get_vertices().len() {
                    let dot = normal.dot(&(object_a.get_vertices()[j] + object_a.get_position()));
                    if dot < a_min { a_min = dot; }
                    if dot > a_max { a_max = dot; }
                }
                if a_max < b_min || b_max < a_min { return false; }
            }

            for i in 0..object_a.get_normals().len() {
                let normal = object_a.get_normals()[i];
                let mut b_min = f32::MAX;
                let mut b_max = f32::MIN;
                for j in 0..object_b.get_vertices().len() {
                    let dot = normal.dot(&(object_b.get_vertices()[j] + object_b.get_position()));
                    if dot < b_min { b_min = dot; }
                    if dot > b_max { b_max = dot; }
                }
                let mut a_min = f32::MAX;
                let mut a_max = f32::MIN;
                for j in 0..object_a.get_vertices().len() {
                    let dot = normal.dot(&(object_a.get_vertices()[j] + object_a.get_position()));
                    if dot < a_min { a_min = dot; }
                    if dot > a_max { a_max = dot; }
                }
                if a_max < b_min || b_max < a_min { return false; }
            }
            return true;
        },
        
        (Object::RigidConvexBody(object_b), Object::Circle(object_a)) |
        (Object::Circle(object_a), Object::RigidConvexBody(object_b)) => {
                for i in 0..object_b.get_normals().len() {
                    let b_to_a = object_a.get_position() - object_b.get_normals()[i].scale(object_a.get_radius()) - object_b.get_vertices()[i] - object_b.get_position();
                    if b_to_a.dot(&object_b.get_normals()[i]) > 0.0 {
                        return false;
                    }
                }
                return true;
        }
    }
}

#[derive(Debug)]
pub enum Object {
    Circle(Circle),
    RigidConvexBody(RigidConvexBody),
}

impl Collidable for Object {
    fn update_position(&mut self, delta: f32) { 
        match self { 
           Object::Circle(object) => object.update_position(delta), 
           Object::RigidConvexBody(object) => object.update_position(delta),
        }
    }
    fn apply_force(&mut self, force: Vector2<f32>) { 
        match self { 
           Object::Circle(object) => object.apply_force(force), 
           Object::RigidConvexBody(object) => object.apply_force(force), 
        }
    }
    fn update_angle(&mut self, delta: f32) { 
        match self { 
           Object::Circle(object) => {}, 
           Object::RigidConvexBody(object) => object.update_angle(delta),
        }
    }
    fn apply_torque(&mut self, torque: f32) { 
        match self { 
           Object::Circle(object) => {}, 
           Object::RigidConvexBody(object) => object.apply_torque(torque), 
        }
    }


    fn get_position(&self) -> Vector2<f32> { 
        match self { 
           Object::Circle(object) => object.get_position(), 
           Object::RigidConvexBody(object) => object.get_position(),
        }
    }
    fn set_position(&mut self, position: Vector2<f32>) { 
        match self { 
           Object::Circle(object) => object.set_position(position), 
           Object::RigidConvexBody(object) => object.set_position(position),
        }
    }
    fn get_mass(&self) -> f32 {
        match self { 
            Object::Circle(object) => object.get_mass(), 
            Object::RigidConvexBody(object) => object.get_mass(),
        }
    }
    fn get_moment_of_inertia(&self) -> f32 {
        match self { 
            Object::Circle(object) => { 0.0 }, 
            Object::RigidConvexBody(object) => object.get_moment_of_inertia(),
        }
    }
}


#[derive(Debug)]
pub enum WorldBoundary {
    Circle { center: Vector2<f32>, radius: f32 },
    Box { bottom_left: Vector2<f32>, dimensions: Vector2<f32> },
}

impl WorldBoundary {
    pub fn apply_boundary(&self, object: &mut Object) {
        match self {
            WorldBoundary::Circle { center, radius } => {
                match object {
                    Object::Circle(point_mass) => {
                        let diff = point_mass.get_position() - center;
                        if diff.magnitude() > radius - point_mass.get_radius() {
                            point_mass.set_position(diff.normalize().scale(radius - point_mass.get_radius()) + center);
                        }
                    },
                    Object::RigidConvexBody(rigid_body) => {
                        let mut position = rigid_body.get_position();
                        for vertex in rigid_body.get_vertices() {
                            let diff = vertex + position - center;
                            if diff.magnitude() > *radius {
                                let delta = diff.normalize().scale(*radius) + center - vertex - position;
                                position += delta;
                            }
                        }
                        rigid_body.set_position(position);
                    },
                }
            },
            WorldBoundary::Box { bottom_left, dimensions } => {
                match object {
                    Object::Circle(point_mass) => {
                        if point_mass.get_position().x - point_mass.get_radius() < bottom_left.x {
                            point_mass.set_position(Vector2::<f32>::new(bottom_left.x + point_mass.get_radius(), point_mass.get_position().y));
                        } else if point_mass.get_position().x + point_mass.get_radius() > bottom_left.x + dimensions.x {
                            point_mass.set_position(Vector2::<f32>::new(bottom_left.x + dimensions.x - point_mass.get_radius(), point_mass.get_position().y));
                        }
                        if point_mass.get_position().y - point_mass.get_radius() < bottom_left.y {
                            point_mass.set_position(Vector2::<f32>::new(point_mass.get_position().x, bottom_left.y + point_mass.get_radius()));
                        } else if point_mass.get_position().y + point_mass.get_radius() > bottom_left.y + dimensions.y {
                            point_mass.set_position(Vector2::<f32>::new(point_mass.get_position().x, bottom_left.y + dimensions.y - point_mass.get_radius()));
                        }
                    },
                    Object::RigidConvexBody(rigid_body) => {
                        let mut position = rigid_body.get_position();
                        for v in rigid_body.get_vertices() {
                            let vertex = v + rigid_body.get_position();
                            if vertex.x < bottom_left.x {
                                let delta = Vector2::<f32>::new(bottom_left.x, vertex.y) - vertex;
                                position += delta;
                            } else if vertex.x > bottom_left.x + dimensions.x {
                                let delta = Vector2::<f32>::new(bottom_left.x + dimensions.x, vertex.y) - vertex;
                                position += delta;
                            }
                            if vertex.y < bottom_left.y {
                                let delta = Vector2::<f32>::new(vertex.x, bottom_left.y) - vertex;
                                position += delta;
                            } else if vertex.y > bottom_left.y + dimensions.y {
                                let delta = Vector2::<f32>::new(vertex.x, bottom_left.y + dimensions.y) - vertex;
                                position += delta;
                            }
                        }
                        rigid_body.set_position(position);
                    },
                }
            },
        }
    }
}


#[derive(Debug)]
pub struct Circle {
    position: Vector2<f32>,     // Meters
    previous: Vector2<f32>,     // Meters
    acceleration: Vector2<f32>, // Meters per Second squared
    radius: f32,                // Meters
    mass: f32,                  // Kilograms
    pub color: Color,
    is_static: bool,
}

impl Collidable for Circle {
    fn update_position(&mut self, delta: f32) {
        if self.is_static { 
            self.position = self.previous;
            return; 
        }
        let velocity = self.position - self.previous;
        self.previous = self.position;
        self.position = self.position + velocity + self.acceleration.scale(delta * delta);
        self.acceleration = Vector2::<f32>::zeros();
    }
    fn apply_force(&mut self, force: Vector2<f32>) {
        self.acceleration += force.unscale(self.mass);
    }

    fn update_angle(&mut self, delta: f32) {}
    fn apply_torque(&mut self, torque: f32) {}

    fn get_position(&self) -> Vector2<f32> {
        self.position
    }
    fn set_position(&mut self, position: Vector2<f32>) {
        self.position = position;
    }
    fn get_mass(&self) -> f32 {
        self.mass
    }
    fn get_moment_of_inertia(&self) -> f32 { 0.0 }
}

impl Circle {
    pub fn new(position: Vector2<f32>, radius: f32, mass: f32, is_static: bool) -> Circle {
        Circle {
            position,
            previous: position,
            acceleration: Vector2::zeros(),
            radius,
            mass,
            color: Color::BLUE.lerp(Color::RED, (mass - 1.0) / 9.0),
            is_static,
        }
    }
    pub fn with(
        position: Vector2<f32>,
        velocity: Vector2<f32>,
        radius: f32,
        mass: f32,
        color: Color,
        is_static: bool) -> Circle {
        Circle {
            position,
            previous: position - velocity,
            acceleration: Vector2::zeros(),
            radius,
            mass,
            color,
            is_static,
        }
    }

    pub fn get_radius(&self) -> f32 {
        self.radius
    }
}

#[derive(Debug)]
pub struct RigidConvexBody {
    position: Vector2<f32>,     // A.K.A Center of Mass MAKE SURE THIS STAYS INSIDE THE OBJECT
    previous: Vector2<f32>,     // Meters
    acceleration: Vector2<f32>, // Meters / Second ^ 2

    angle: f32,                 // Radians
    previous_angle: f32,        // Radians
    angular_acceleration: f32,  // Radians / Second ^ 2
    
    vertices: Vec<Vector2<f32>>, // CCW wrapping
    normals: Vec<Vector2<f32>>,

    mass: f32,                  // Kilograms
    moment_of_inertia: f32,     // Kilogram * Meters ^ 2
    pub color: Color,
    is_static: bool,
}

impl Collidable for RigidConvexBody {
    fn update_position(&mut self, delta: f32) {
        if self.is_static { 
            self.position = self.previous;
            self.angle = self.previous_angle;
            return; 
        }

        let velocity = self.position - self.previous;
        self.previous = self.position;
        self.position = self.position + velocity + self.acceleration.scale(delta * delta);
        self.acceleration = Vector2::<f32>::zeros();
    }
    fn apply_force(&mut self, force: Vector2<f32>) {
        self.acceleration += force.unscale(self.mass);
    }
    fn update_angle(&mut self, delta: f32) { 
        let angular_velocity = self.angle - self.previous_angle;
        self.previous_angle = self.angle;
        self.angle = self.angle + angular_velocity + self.angular_acceleration * delta * delta;
        self.angular_acceleration = 0.0;

        let mut change = self.angle - self.previous_angle;
        while change > 2.0 * PI {
            change -= 2.0 * PI;
        }
        while change < 0.0 {
            change += 2.0 * PI;
        }
        for vertex in &mut self.vertices {
            vertex.x = vertex.x * change.cos() - vertex.y * change.sin();
            vertex.y = vertex.x * change.sin() + vertex.y * change.cos();
        }

        self.normals = Vec::new();
        for i in 0..self.vertices.len() {
            let edge = self.vertices[i] - self.vertices.get(i + 1).unwrap_or(&self.vertices[0]);
            let normal = Vector2::<f32>::new(-edge.y, edge.x).normalize();
            self.normals.push(normal);
        }
    }
    fn apply_torque(&mut self, torque: f32) {
        self.angular_acceleration += torque / self.moment_of_inertia;
    }

    fn get_position(&self) -> Vector2<f32> {
        self.position
    }
    fn set_position(&mut self, position: Vector2<f32>) {
        self.position = position;
    }
    fn get_mass(&self) -> f32 {
        self.mass
    }
    fn get_moment_of_inertia(&self) -> f32 {
        self.moment_of_inertia
    }
}

impl RigidConvexBody {
    pub fn new(position: Vector2<f32>, vertices: Vec<Vector2<f32>>, mass: f32, color: Color, is_static: bool) -> RigidConvexBody {
        let mut normals = Vec::new();
        for i in 0..vertices.len() {
            let edge = vertices[i] - vertices.get(i + 1).unwrap_or(&vertices[0]);
            let normal = Vector2::<f32>::new(edge.y, -edge.x).normalize();
            normals.push(normal);
        }

        let angle = rand::rng().random_range(0.0..2.0 * PI);

        RigidConvexBody {
            position,
            previous: position,
            acceleration: Vector2::<f32>::zeros(),

            angle,                 
            previous_angle: angle,        
            angular_acceleration: 0.0,

            vertices,
            normals,

            mass,
            moment_of_inertia: mass,
            color,
            is_static,
        }
    }

    pub fn get_vertices<'a>(&'a self) -> &'a Vec<Vector2<f32>> {
        &self.vertices
    }
    pub fn get_vertices_mut<'a>(&'a mut self) -> &'a mut Vec<Vector2<f32>> {
        &mut self.vertices
    }
    pub fn get_normals<'a>(&'a self) -> &'a Vec<Vector2<f32>> {
        &self.normals
    }
}
