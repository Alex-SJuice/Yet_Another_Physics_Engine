use na::{Rotation2, Vector2};
use raylib::core::color::Color;
use std::f32::consts::PI;
use rand::prelude::*;
use crate::maths::Pose;
use crate::maths;

#[derive(Debug)]
pub enum WorldBoundary {
    Circle { center: Vector2<f32>, radius: f32 },
    Box { bottom_left: Vector2<f32>, dimensions: Vector2<f32> },
    None,
}

impl WorldBoundary {
    pub fn apply_boundary(&self, object: &mut Object) {
        match self {
            WorldBoundary::None => {},
            WorldBoundary::Circle { center, radius: world_radius } => {
                match object.shape() {
                    Shape::Circle{ radius: object_radius } => {
                        let axis = object.position().linear - center;
                        if axis.magnitude() + object_radius > *world_radius {
                            object.set_position(axis.normalize().scale(*world_radius - object_radius) + center);
                            let mut velocity = object.velocity();
                            velocity.linear -= axis.normalize().scale(velocity.linear.magnitude() * (object.restitution()));
                            object.set_velocity(velocity);
                        }
                    },
                    Shape::ConvexPolygon{ vertices } => {
                        let mut position = object.position().linear;
                        let mut velocity = object.velocity(); 
                        for vertex in vertices {
                           let axis = vertex + object.position().linear - center;
                            if axis.magnitude() > *world_radius {
                                position -= vertex + object.position().linear - axis.normalize().scale(*world_radius) - center;
                                velocity.linear -= axis.normalize().scale(velocity.linear.magnitude() * (object.restitution()));
                            } 
                        }
                        object.set_position(position);
                        object.set_velocity(velocity);
                    },
                }
            },
            WorldBoundary::Box { bottom_left, dimensions } => {
                match object.shape() {
                    Shape::Circle{ radius } => {
                        let mut position = object.position().linear;
                        let mut reflect = 0;
                        if position.x - radius < bottom_left.x { 
                            position.x = bottom_left.x + radius; 
                            reflect = 1;
                        }
                        if position.x + radius > bottom_left.x + dimensions.x { 
                            position.x = bottom_left.x + dimensions.x - radius; 
                            reflect = 1;
                        }
                        if position.y - radius < bottom_left.y { 
                            position.y = bottom_left.y + radius; 
                            reflect = 2;
                        }
                        if position.y + radius > bottom_left.y + dimensions.y { 
                            position.y = bottom_left.y + dimensions.y - radius; 
                            reflect = 2;
                        }
                        object.set_position(position);

                        let mut velocity = object.velocity();
                        match reflect {
                            1 => {
                                velocity.linear.x *= -object.restitution();
                                object.set_velocity(velocity);
                            },
                            2 => {
                                velocity.linear.y *= - object.restitution();
                                object.set_velocity(velocity);
                            }
                            other => {},
                        }
                    },
                    Shape::ConvexPolygon{ vertices } => {
                        let mut position = object.position().linear;
                        let mut reflect = 0;
                        for vertex in vertices {
                            if vertex.x + position.x < bottom_left.x { 
                                position.x -= vertex.x + position.x - bottom_left.x;
                                reflect = 1;
                            }
                            if vertex.x + position.x > bottom_left.x + dimensions.x { 
                                position.x -= vertex.x + position.x - bottom_left.x - dimensions.x; 
                                reflect = 1;
                            }
                            if vertex.y + position.y < bottom_left.y { 
                                position.y -= vertex.y + position.y - bottom_left.y;
                                reflect = 2;
                            }
                            if vertex.y + position.y > bottom_left.y + dimensions.y {
                                position.y -= vertex.y + position.y - bottom_left.y - dimensions.y; 
                                reflect = 2;
                            }

                            
                        }
                        object.set_position(position);

                        let mut velocity = object.velocity();
                        match reflect {
                            1 => {
                                velocity.linear.x *= -object.restitution();
                                object.set_velocity(velocity);
                            },
                            2 => {
                                velocity.linear.y *= -object.restitution();
                                object.set_velocity(velocity);
                            }
                            other => {},
                        }
                    },
                }
            },
        }
    }
}


#[derive(Debug)]
pub struct Object {
    position: Pose,         // m, rad
    velocity: Pose,         // m/s, rad/s

    mass: f32,              // kg
    moment_of_inertia: f32, // kg m^2
    restitution: f32,
    is_static: bool,
    shape: Shape,
    color: Color,
}

#[derive(Debug)]
pub enum Shape {
    Circle {
        radius: f32,
    },
    ConvexPolygon {
        vertices: Vec<Vector2<f32>>,
    },
}

impl Object {
    pub fn update_dynamics(&mut self, delta: f32) {
        self.position.linear += self.velocity.linear.scale(delta);
        self.position.angular += self.velocity.angular * delta;

        if let Shape::ConvexPolygon{ ref mut vertices } = self.shape {
            for vertex in vertices {
                *vertex = Rotation2::new(self.velocity.angular * delta) * *vertex;
            }
        }
    }

    pub fn apply_force(&mut self, force: Pose, delta: f32) {
        self.velocity.linear += force.linear.unscale(self.mass / delta);
        self.velocity.angular += force.angular / self.moment_of_inertia * delta;
    }

    pub fn is_colliding(a: &Object, b: &Object) -> bool {
        match (a.shape(), b.shape()) {
            (Shape::ConvexPolygon{ vertices: a_vertices }, Shape::ConvexPolygon{ vertices: b_vertices }) => {
                for i in 0..b_vertices.len() {
                    let normal = maths::normal(b_vertices[i], *b_vertices.get(i + 1).unwrap_or(&b_vertices[0]));
                    let mut b_min = f32::MAX;
                    let mut b_max = f32::MIN;
                    for j in 0..b_vertices.len() {
                        let dot = normal.dot(&(b_vertices[j] + b.position().linear));
                        if dot < b_min { b_min = dot; }
                        if dot > b_max { b_max = dot; }
                    }
                    let mut a_min = f32::MAX;
                    let mut a_max = f32::MIN;
                    for j in 0..a_vertices.len() {
                        let dot = normal.dot(&(a_vertices[j] + a.position().linear));
                        if dot < a_min { a_min = dot; }
                        if dot > a_max { a_max = dot; }
                    }
                    if a_max < b_min || b_max < a_min { return false; }
                }
                for i in 0..a_vertices.len() {
                    let normal = maths::normal(a_vertices[i], *a_vertices.get(i + 1).unwrap_or(&a_vertices[0]));
                    let mut b_min = f32::MAX;
                    let mut b_max = f32::MIN;
                    for j in 0..b_vertices.len() {
                        let dot = normal.dot(&(b_vertices[j] + b.position().linear));
                        if dot < b_min { b_min = dot; }
                        if dot > b_max { b_max = dot; }
                    }
                    let mut a_min = f32::MAX;
                    let mut a_max = f32::MIN;
                    for j in 0..a_vertices.len() {
                        let dot = normal.dot(&(a_vertices[j] + a.position().linear));
                        if dot < a_min { a_min = dot; }
                        if dot > a_max { a_max = dot; }
                    }
                    if a_max < b_min || b_max < a_min { return false; }
                }
                return true;
            },
            (Shape::Circle{ radius: a_radius }, Shape::Circle{ radius: b_radius }) => {
                let collision_axis = a.position().linear - b.position().linear;
                collision_axis.magnitude() < a_radius + b_radius
            },
            (Shape::ConvexPolygon{ vertices }, Shape::Circle{ radius }) |
            (Shape::Circle{ radius }, Shape::ConvexPolygon{ vertices }) => {
                for i in 0..vertices.len() {
                    let normal = maths::normal(vertices[i], *vertices.get(i + 1).unwrap_or(&vertices[0]));
                    let mut p_min = f32::MAX;
                    let mut p_max = f32::MIN;
                    for j in 0..vertices.len() {
                        let dot = normal.dot(&(vertices[j] + 
                            match b.shape() { Shape::ConvexPolygon{..} => b.position().linear, Shape::Circle{..} => a.position().linear }));
                        if dot < p_min { p_min = dot; }
                        if dot > p_max { p_max = dot; }
                    } 
                    let mut c_min = f32::MAX;
                    let mut c_max = f32::MIN;
                    let dot = normal.dot(&(normal.scale(*radius) + 
                            match a.shape() { Shape::ConvexPolygon{..} => b.position().linear, Shape::Circle{..} => a.position().linear }));
                        if dot < c_min { c_min = dot; }
                        if dot > c_max { c_max = dot; }
                    let dot = normal.dot(&(-normal.scale(*radius) + 
                            match a.shape() { Shape::ConvexPolygon{..} => b.position().linear, Shape::Circle{..} => a.position().linear }));
                        if dot < c_min { c_min = dot; }
                        if dot > c_max { c_max = dot; }

                    if c_max < p_min || p_max < c_min { return false; }
                }
                return true;
            },
        }
    }

    pub fn resolve_collision(a: &mut Object, b: &mut Object) {
        let (depth, collision_axis) = match (a.shape(), b.shape()) {
            (Shape::ConvexPolygon{ vertices: a_vertices }, Shape::ConvexPolygon{ vertices: b_vertices }) => {
                // Find collision depth and normal
                let mut depth = f32::MAX;
                let mut collision_axis = Vector2::<f32>::zeros();
                for i in 0..b_vertices.len() {
                    let normal = maths::normal(b_vertices[i], *b_vertices.get(i + 1).unwrap_or(&b_vertices[0]));
                    let mut b_min = f32::MAX;
                    let mut b_max = f32::MIN;
                    for j in 0..b_vertices.len() {
                        let dot = normal.dot(&(b_vertices[j] + b.position().linear));
                        if dot < b_min { b_min = dot; }
                        if dot > b_max { b_max = dot; }
                    }
                    let mut a_min = f32::MAX;
                    let mut a_max = f32::MIN;
                    for j in 0..a_vertices.len() {
                        let dot = normal.dot(&(a_vertices[j] + a.position().linear));
                        if dot < a_min { a_min = dot; }
                        if dot > a_max { a_max = dot; }
                    }

                    if a_max < b_min || b_max < a_min { continue; }
                    let d1 = a_max - b_min;
                    let d2 = b_max - a_min;
                    if d1 < d2 {
                        if d1 < depth {
                            depth = d1;
                            collision_axis = normal.scale(-1.0);
                        }
                    } else {
                        if d2 < depth {
                            depth = d2;
                            collision_axis = normal;
                        }
                    }
                }
                for i in 0..a_vertices.len() {
                    let normal = maths::normal(a_vertices[i], *a_vertices.get(i + 1).unwrap_or(&a_vertices[0]));
                    let mut b_min = f32::MAX;
                    let mut b_max = f32::MIN;
                    for j in 0..b_vertices.len() {
                        let dot = normal.dot(&(b_vertices[j] + b.position().linear));
                        if dot < b_min { b_min = dot; }
                        if dot > b_max { b_max = dot; }
                    }
                    let mut a_min = f32::MAX;
                    let mut a_max = f32::MIN;
                    for j in 0..a_vertices.len() {
                        let dot = normal.dot(&(a_vertices[j] + a.position().linear));
                        if dot < a_min { a_min = dot; }
                        if dot > a_max { a_max = dot; }
                    }

                    if a_max < b_min || b_max < a_min { continue; }
                    let d1 = a_max - b_min;
                    let d2 = b_max - a_min;
                    if d1 < d2 {
                        if d1 < depth {
                            depth = d1;
                            collision_axis = normal.scale(-1.0);
                        }
                    } else {
                        if d2 < depth {
                            depth = d2;
                            collision_axis = normal;
                        }
                    }
                }
                (depth, collision_axis)
            },
            (Shape::Circle{ radius: a_radius }, Shape::Circle{ radius: b_radius }) => {
                let collision_axis = a.position().linear - b.position().linear;
                let depth = a_radius + b_radius - collision_axis.magnitude();
                (depth, collision_axis)
            },
            (Shape::ConvexPolygon{ vertices }, Shape::Circle{ radius }) |
            (Shape::Circle{ radius }, Shape::ConvexPolygon{ vertices }) => {
                // Find collision depth and normal
                let mut depth = f32::MAX;
                let mut collision_axis = Vector2::<f32>::zeros();
                for i in 0..vertices.len() {
                    let normal = maths::normal(vertices[i], *vertices.get(i + 1).unwrap_or(&vertices[0]));
                    let mut p_min = f32::MAX;
                    let mut p_max = f32::MIN;
                    for j in 0..vertices.len() {
                        let dot = normal.dot(&(vertices[j] + 
                            match b.shape() { Shape::ConvexPolygon{..} => b.position().linear, Shape::Circle{..} => a.position().linear }));
                        if dot < p_min { p_min = dot; }
                        if dot > p_max { p_max = dot; }
                    } 
                    let mut c_min = f32::MAX;
                    let mut c_max = f32::MIN;
                    let dot = normal.dot(&(normal.scale(*radius) + 
                            match a.shape() { Shape::ConvexPolygon{..} => b.position().linear, Shape::Circle{..} => a.position().linear }));
                        if dot < c_min { c_min = dot; }
                        if dot > c_max { c_max = dot; }
                    let dot = normal.dot(&(-normal.scale(*radius) + 
                            match a.shape() { Shape::ConvexPolygon{..} => b.position().linear, Shape::Circle{..} => a.position().linear }));
                        if dot < c_min { c_min = dot; }
                        if dot > c_max { c_max = dot; }

                    if c_max < p_min || p_max < c_min { continue; }
                    let d1 = c_max - p_min;
                    let d2 = p_max - c_min;
                    if d1 < d2 {
                        if d1 < depth {
                            depth = d1;
                            collision_axis = normal;
                            if let Shape::Circle{..} = a.shape() {
                                collision_axis = normal.scale(-1.0);
                            }
                        }
                    } else {
                        if d2 < depth {
                            depth = d2;
                            collision_axis = normal;
                            if let Shape::Circle{..} = b.shape() {
                                collision_axis = normal.scale(-1.0);
                            }

                        }
                    }
                }
                (depth, collision_axis)
            },
        };

        // resolve collision
        let mass_total = a.mass() + b.mass();
        let old = a.position().linear;
        a.set_position(old + 
            if collision_axis.magnitude() == 0.0 { Vector2::new(1.0, 0.0) } else { collision_axis.normalize() }
            .scale(b.mass() / mass_total * depth));
        let old = b.position().linear;
        b.set_position(old - 
            if collision_axis.magnitude() == 0.0 { Vector2::new(1.0, 0.0) } else { collision_axis.normalize() }
            .scale(a.mass() / mass_total * depth));
        // find contact points
        
        // apply impulses

    }

    pub fn new(position: Pose,  velocity: Pose, mass: f32, moment_of_inertia: f32, restitution: f32, is_static: bool, shape: Shape, color: Color) -> Object {
        Object {
            position,         // m, rad
            velocity,         // m/s, rad/s

            mass,              // kg
            moment_of_inertia, // kg m^2
            restitution,
            is_static,
            shape,
            color,
        }
    }
    pub fn basic(position: Pose, mass: f32, is_static: bool, shape: Shape) -> Object {
        Object {
            position,
            velocity: Pose::zeros(),

            mass,
            moment_of_inertia: mass,
            restitution: 0.0,
            is_static,
            shape,
            color: Color::color_from_hsv(rand::rng().random_range(0.0..360.0), 1.0, 1.0),
        }
    }

    pub fn set_position(&mut self, position: Vector2<f32>) {
        self.position.linear = position;
    }
    pub fn set_angle(&mut self, angle: f32) {
        self.position.angular = angle;
    }

    pub fn set_velocity(&mut self, velocity: Pose) {
        self.velocity = velocity;
    }

    pub fn position(&self) -> Pose { self.position }
    pub fn velocity(&self) -> Pose { self.velocity }
    pub fn mass(&self) -> f32 { self.mass } 
    pub fn moment_of_inertia(&self) -> f32 { self.moment_of_inertia }
    pub fn restitution(&self) -> f32 { self.restitution }
    pub fn shape<'a>(&'a self) -> &'a Shape { &self.shape } 
    pub fn color(&self) -> Color { self.color }
}
