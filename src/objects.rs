use na::{Rotation2, Vector2};
use raylib::core::color::Color;
use std::f32::consts::PI;
use rand::prelude::*;
use crate::maths::Pose;
use crate::maths;
use std::f32::consts::FRAC_PI_2;

#[derive(Debug)]
pub enum WorldBoundary {
    Circle { center: Vector2<f32>, radius: f32 }, // Need major rework
    Box { bottom_left: Vector2<f32>, dimensions: Vector2<f32>, boxes: Vec<Object> },
    None,
}

impl WorldBoundary {
    pub fn apply_boundary(&mut self, object: &mut Object) {
        match self {
            WorldBoundary::None => {},
            WorldBoundary::Circle { center, radius: world_radius } => {
                match object.shape() {
                    Shape::Circle{ radius: object_radius } => {
                        let axis = object.position().linear - *center;
                        if axis.magnitude() + object_radius > *world_radius {
                            object.set_position(axis.normalize().scale(*world_radius - object_radius) + *center);
                            let axis = object.position().linear - *center;
                            let mut velocity = object.velocity();
                            velocity.linear -= axis.normalize().scale(axis.normalize().dot(&velocity.linear) * (1.0 + object.restitution()));
                            object.set_velocity(velocity);
                        }
                    },
                    Shape::ConvexPolygon{ vertices } => {
                        let mut position = object.position().linear;
                        let mut velocity = object.velocity(); 
                        for vertex in vertices {
                           let axis = vertex + object.position().linear - *center;
                            if axis.magnitude() > *world_radius {
                                position -= vertex + object.position().linear - axis.normalize().scale(*world_radius) - *center;
                                let delta_v = axis.normalize().scale(axis.normalize().dot(&(velocity.linear + Rotation2::new(FRAC_PI_2) * axis.normalize().scale(velocity.angular))));
                                velocity.linear -= vertex.normalize().scale(vertex.normalize().dot(&delta_v) * (1.0 + object.restitution()));
                                velocity.angular -= (Rotation2::new(FRAC_PI_2) * vertex.normalize()).dot(&delta_v) * (1.0 + object.restitution());
                            } 
                        }
                        object.set_position(position);
                        object.set_velocity(velocity);
                    },
                }
            },
            WorldBoundary::Box { bottom_left, dimensions, boxes } => {
                for edge in boxes {
                    if Object::is_colliding(edge, object) {
                        Object::resolve_collision(edge, object);
                    }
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
    Circle { radius: f32, },
    ConvexPolygon { vertices: Vec<Vector2<f32>>, },
}

impl Object {
    pub fn update_dynamics(&mut self, delta: f32) {
        if self.is_static { 
            self.velocity = Pose::zeros();
            return; 
        }
        if self.position.linear.x.is_nan() || self.position.linear.y.is_nan() {
            self.position.linear = Vector2::<f32>::zeros();
        }
        if self.position.angular.is_nan() {
            self.position.angular = 0.0;
        }
        if self.velocity.linear.x.is_nan() || self.velocity.linear.y.is_nan() {
            self.velocity.linear = Vector2::<f32>::zeros();
        }
        if self.velocity.angular.is_nan() {
            self.velocity.angular = 0.0;
        }
        self.position.linear += self.velocity.linear.scale(delta);
        self.position.angular += self.velocity.angular * delta;

        if let Shape::ConvexPolygon{ ref mut vertices } = self.shape {
            for vertex in vertices {
                *vertex = Rotation2::new(self.velocity.angular * delta) * *vertex;
            }
        }
    }

    pub fn apply_force(&mut self, force: Pose, delta: f32) {
        if self.is_static { return; }
        self.velocity.linear += force.linear.unscale(self.mass / delta);
        self.velocity.angular += force.angular / self.moment_of_inertia * delta;
    }

    pub fn is_colliding(a: &Object, b: &Object) -> bool {
        // Broad phase
        match (a.shape(), b.shape()) {
            (Shape::ConvexPolygon{ vertices: a_vertices }, Shape::ConvexPolygon{ vertices: b_vertices }) => {
                let mut ax_min = f32::MAX;
                let mut ay_min = f32::MAX;
                let mut ax_max = f32::MIN;
                let mut ay_max = f32::MIN;
                for i in 0..a_vertices.len() {
                    let position = a_vertices[i] + a.position().linear;
                    if position.x > ax_max { ax_max = position.x; }
                    if position.y > ay_max { ay_max = position.y; }
                    if position.x < ax_min { ax_min = position.x; }
                    if position.y < ay_min { ay_min = position.y; }
                }
                let mut bx_min = f32::MAX;
                let mut by_min = f32::MAX;
                let mut bx_max = f32::MIN;
                let mut by_max = f32::MIN;
                for i in 0..b_vertices.len() {
                    let position = b_vertices[i] + b.position().linear;
                    if position.x > bx_max { bx_max = position.x; }
                    if position.y > by_max { by_max = position.y; }
                    if position.x < bx_min { bx_min = position.x; }
                    if position.y < by_min { by_min = position.y; }
                }
                if by_min > ay_max || ay_min > by_max || bx_min > ax_max || ax_min > bx_max { return false; }
            },
            (Shape::Circle{ radius: a_radius }, Shape::Circle{ radius: b_radius }) => {
                
            },
            (Shape::ConvexPolygon{ vertices }, Shape::Circle{ radius }) |
            (Shape::Circle{ radius }, Shape::ConvexPolygon{ vertices }) => {
                let mut x_min = f32::MAX;
                let mut y_min = f32::MAX;
                let mut x_max = f32::MIN;
                let mut y_max = f32::MIN;
                for i in 0..vertices.len() {
                    let position = vertices[i] + match a.shape() { Shape::Circle{..} => b.position().linear, Shape::ConvexPolygon{..} => a.position().linear, };
                    if position.x > x_max { x_max = position.x; }
                    if position.y > y_max { y_max = position.y; }
                    if position.x < x_min { x_min = position.x; }
                    if position.y < y_min { y_min = position.y; }
                }
                let position = match a.shape() { Shape::Circle{..} => a.position().linear, Shape::ConvexPolygon{..} => b.position().linear, };
                if  position.y - radius > y_max ||
                    y_min > position.y + radius ||
                    position.x - radius > x_max ||
                    x_min > position.x + radius 
                 { return false; }
            }
        };
        // Narrow phase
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
        if a.is_static() && b.is_static() { return; }
        // contact_offset_a = contact point's offset from a's position
        let (depth, collision_axis, contact_offset_a) = match (a.shape(), b.shape()) {
            (Shape::ConvexPolygon{ vertices: a_vertices }, Shape::ConvexPolygon{ vertices: b_vertices }) => {
                // Find collision depth and normal
                let mut depth = f32::MAX;
                let mut collision_axis = Vector2::<f32>::zeros();
                let mut contact_offset = Vector2::<f32>::zeros();
                for i in 0..b_vertices.len() {
                    let normal = maths::normal(b_vertices[i], *b_vertices.get(i + 1).unwrap_or(&b_vertices[0]));
                    let mut b_min = f32::MAX;
                    let mut b_max = f32::MIN;
                    for j in 0..b_vertices.len() {
                        let dot = normal.dot(&(b_vertices[j] + b.position().linear));
                        if dot < b_min { b_min = dot; }
                        if dot > b_max { b_max = dot; }
                    }
                    let mut point1 = Vector2::<f32>::zeros();
                    let mut point2 = Vector2::<f32>::zeros();
                    let mut a_min = f32::MAX;
                    let mut a_max = f32::MIN;
                    for j in 0..a_vertices.len() {
                        let dot = normal.dot(&(a_vertices[j] + a.position().linear));
                        if dot < a_min { a_min = dot; point1 = a_vertices[j]; }
                        if dot > a_max { a_max = dot; point2 = a_vertices[j]; }
                    }

                    if a_max < b_min || b_max < a_min { return; }
                    let d1 = a_max - b_min;
                    let d2 = b_max - a_min;
                    if d1 < d2 {
                        if d1 < depth {
                            depth = d1;
                            collision_axis = normal.scale(-1.0);
                            contact_offset = point2;
                        }
                    } else {
                        if d2 < depth {
                            depth = d2;
                            collision_axis = normal;
                            contact_offset = point1;
                        }
                    }
                }
                for i in 0..a_vertices.len() {
                    let normal = maths::normal(a_vertices[i], *a_vertices.get(i + 1).unwrap_or(&a_vertices[0]));
                    let mut point1 = Vector2::<f32>::zeros();
                    let mut point2 = Vector2::<f32>::zeros();
                    let mut b_min = f32::MAX;
                    let mut b_max = f32::MIN;
                    for j in 0..b_vertices.len() {
                        let dot = normal.dot(&(b_vertices[j] + b.position().linear));
                        if dot < b_min { b_min = dot; point1 = b_vertices[j]; }
                        if dot > b_max { b_max = dot; point2 = b_vertices[j]; }
                    }
                    let mut a_min = f32::MAX;
                    let mut a_max = f32::MIN;
                    for j in 0..a_vertices.len() {
                        let dot = normal.dot(&(a_vertices[j] + a.position().linear));
                        if dot < a_min { a_min = dot; }
                        if dot > a_max { a_max = dot; }
                    }


                    if a_max < b_min || b_max < a_min { return; }
                    let d1 = a_max - b_min;
                    let d2 = b_max - a_min;
                    if d1 < d2 {
                        if d1 < depth {
                            depth = d1;
                            collision_axis = normal.scale(-1.0);
                            contact_offset = point1 + b.position().linear - a.position().linear;
                        }
                    } else {
                        if d2 < depth {
                            depth = d2;
                            collision_axis = normal;
                            contact_offset = point2 + b.position().linear - a.position().linear;
                        }
                    }
                }
                (depth, collision_axis, contact_offset)
            },
            (Shape::Circle{ radius: a_radius }, Shape::Circle{ radius: b_radius }) => {
                let collision_axis = a.position().linear - b.position().linear;
                let depth = a_radius + b_radius - collision_axis.magnitude();
                let contact_offset = collision_axis.normalize().scale(*a_radius);
                (depth, collision_axis, contact_offset)
            },
            (Shape::ConvexPolygon{ vertices }, Shape::Circle{ radius }) |
            (Shape::Circle{ radius }, Shape::ConvexPolygon{ vertices }) => {
                // Find collision depth and normal
                let circle_position = match a.shape() { Shape::ConvexPolygon{..} => b.position().linear, Shape::Circle{..} => a.position().linear };
                let polygon_position = match b.shape() { Shape::ConvexPolygon{..} => b.position().linear, Shape::Circle{..} => a.position().linear };
                let mut depth = f32::MAX;
                let mut collision_axis = Vector2::<f32>::zeros();
                let mut contact_offset;
                for i in 0..vertices.len() {
                    let normal = maths::normal(vertices[i], *vertices.get(i + 1).unwrap_or(&vertices[0]));
                    let mut p_min = f32::MAX;
                    let mut p_max = f32::MIN;
                    for j in 0..vertices.len() {
                        let dot = normal.dot(&(vertices[j] + 
                            polygon_position));
                        if dot < p_min { p_min = dot; }
                        if dot > p_max { p_max = dot; }
                    } 
                    let mut c_min = f32::MAX;
                    let mut c_max = f32::MIN;
                    let dot = normal.dot(&(normal.scale(*radius) + 
                            circle_position));
                        if dot < c_min { c_min = dot; }
                        if dot > c_max { c_max = dot; }
                    let dot = normal.dot(&(-normal.scale(*radius) + 
                            circle_position));
                        if dot < c_min { c_min = dot; }
                        if dot > c_max { c_max = dot; }

                    if c_max < p_min || p_max < c_min { return; }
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
                let mut closest = 0;
                for i in 1..vertices.len() {
                    if (vertices[i] + polygon_position - circle_position).magnitude()
                    < (vertices[closest] + polygon_position - circle_position).magnitude() { closest = i; }     
                }
                let normal = (circle_position - vertices[closest] - polygon_position).normalize();
                let mut p_min = f32::MAX;
                let mut p_max = f32::MIN;
                for j in 0..vertices.len() {
                    let dot = normal.dot(&(vertices[j] + 
                        polygon_position ));
                    if dot < p_min { p_min = dot; }
                    if dot > p_max { p_max = dot; }
                } 
                let mut c_min = f32::MAX;
                let mut c_max = f32::MIN;
                let dot = normal.dot(&(normal.scale(*radius) + 
                        circle_position));
                    if dot < c_min { c_min = dot; }
                    if dot > c_max { c_max = dot; }
                let dot = normal.dot(&(-normal.scale(*radius) + 
                        circle_position));
                    if dot < c_min { c_min = dot; }
                    if dot > c_max { c_max = dot; }

                if (c_max < p_min || p_max < c_min) {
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
                match a.shape() {
                    Shape::Circle{..} => {
                        contact_offset = collision_axis.normalize().scale(*radius);
                    },
                    Shape::ConvexPolygon{..} => {
                        contact_offset = collision_axis.normalize().scale(*radius) + b.position().linear - a.position().linear;
                    }
                }
                (depth, collision_axis, contact_offset)
            },
        };

        // resolve collision
        let normal = collision_axis.normalize();
        if a.is_static() {
            let old = b.position().linear;
            b.set_position(old - 
                if collision_axis.magnitude() == 0.0 { Vector2::new(1.0, 0.0) } else { normal }
                .scale(depth));
        } else if b.is_static() {
            let old = a.position().linear;
            a.set_position(old + 
                if collision_axis.magnitude() == 0.0 { Vector2::new(1.0, 0.0) } else { normal }
                .scale(depth));
        } else {
            let mass_total = a.mass() + b.mass();
            let old = a.position().linear;
            a.set_position(old + 
                if collision_axis.magnitude() == 0.0 { Vector2::new(1.0, 0.0) } else { normal }
                .scale(b.mass() / mass_total * depth));
            let old = b.position().linear;
            b.set_position(old - 
                if collision_axis.magnitude() == 0.0 { Vector2::new(1.0, 0.0) } else { normal }
                .scale(a.mass() / mass_total * depth));
        }

        let contact_offset_b: Vector2<f32> = contact_offset_a + a.position().linear - b.position().linear;
        
        // apply impulses - No friction for now, only applying a normal impulse
        let mut delta_v = 
            a.velocity().linear + Rotation2::new(FRAC_PI_2) * contact_offset_a.scale(a.velocity().angular)
            - b.velocity().linear - Rotation2::new(FRAC_PI_2) * contact_offset_b.scale(b.velocity().angular);
        if normal.dot(&delta_v) > 0.0 { return; } // Moving away, no force applied
        if a.is_static() {
            let kn = 1.0 / b.mass() + (contact_offset_b.perp(&normal)).powf(2.0) / b.moment_of_inertia();
            let restitution = b.restitution();
            let impulse_b = normal.scale(normal.dot(&delta_v) / -kn * (1.0 + restitution));
            b.apply_force(Pose::new(
                contact_offset_b.normalize().scale(-contact_offset_b.normalize().dot(&impulse_b)),
                - (Rotation2::new(FRAC_PI_2) * contact_offset_b).normalize().dot(&impulse_b)),
                1.0);
        } else if b.is_static() {
            let kn = 1.0 / a.mass() + (contact_offset_a.perp(&normal)).powf(2.0) / a.moment_of_inertia();
            let restitution = a.restitution();
            let impulse_a = normal.scale(normal.dot(&delta_v) / kn * (1.0 + restitution));
            a.apply_force(Pose::new(
                contact_offset_a.normalize().scale(-contact_offset_a.normalize().dot(&impulse_a)),
                - (Rotation2::new(FRAC_PI_2) * contact_offset_a).normalize().dot(&impulse_a)),
                1.0);
        } else {
            let kn = 1.0 / a.mass() + 1.0 / b.mass() + (contact_offset_a.perp(&normal)).powf(2.0) / a.moment_of_inertia() + (contact_offset_b.perp(&normal)).powf(2.0) / b.moment_of_inertia();
            let restitution = (a.restitution() + b.restitution()) / 2.0;
            let impulse_a = normal.scale(normal.dot(&delta_v) / kn * (1.0 + restitution));
            let impulse_b = normal.scale(normal.dot(&delta_v) / -kn * (1.0 + restitution));
            a.apply_force(Pose::new(
                contact_offset_a.normalize().scale(-contact_offset_a.normalize().dot(&impulse_a)),
                - (Rotation2::new(FRAC_PI_2) * contact_offset_a).normalize().dot(&impulse_a)),
                1.0);
            b.apply_force(Pose::new(
                contact_offset_b.normalize().scale(-contact_offset_b.normalize().dot(&impulse_b)),
                - (Rotation2::new(FRAC_PI_2) * contact_offset_b).normalize().dot(&impulse_b)),
                1.0);
        }
    }

    pub fn set_position(&mut self, position: Vector2<f32>) {
        if self.is_static { return; }
        self.position.linear = position;
    }
    pub fn set_angle(&mut self, angle: f32) {
        if self.is_static { return; }
        self.position.angular = angle;
    }
    pub fn set_velocity(&mut self, velocity: Pose) {
        if self.is_static { return; }
        self.velocity = velocity;
    }

    pub fn position(&self) -> Pose { self.position }
    pub fn velocity(&self) -> Pose { self.velocity }
    pub fn mass(&self) -> f32 { self.mass } 
    pub fn moment_of_inertia(&self) -> f32 { self.moment_of_inertia }
    pub fn restitution(&self) -> f32 { self.restitution }
    pub fn shape<'a>(&'a self) -> &'a Shape { &self.shape } 
    pub fn color(&self) -> Color { self.color }
    pub fn is_static(&self) -> bool { self.is_static }
}

pub struct ObjectFactory {
    position: Pose,
    velocity: Pose,
    mass: f32,
    moment_of_inertia: f32,
    restitution: f32,
    is_static: bool,
    shape: Shape,
    color: Color,
}

impl ObjectFactory {
    pub fn new() -> ObjectFactory {
        ObjectFactory {
            position: Pose::zeros(),
            velocity: Pose::zeros(),
            mass: 1.0,
            moment_of_inertia: 1.0,
            restitution: 1.0,
            is_static: false,
            shape: Shape::Circle{ radius: 1.0 },
            color: Color::color_from_hsv(rand::rng().random_range(0.0..360.0), 1.0, 1.0),
        }
    }
    pub fn build(self) -> Object {
        Object {
            position: self.position,
            velocity: self.velocity,
            mass: self.mass,
            moment_of_inertia: self.moment_of_inertia,
            restitution: self.restitution,
            is_static: self.is_static,
            shape: self.shape,
            color: self.color,
        }
    }

    pub fn position(mut self, position: Pose) -> Self {
        self.position = position;
        return self;
    }
    pub fn velocity(mut self, velocity: Pose) -> Self {
        self.velocity = velocity;
        return self;
    }
    pub fn mass(mut self, mass: f32) -> Self {
        self.mass = mass;
        return self;
    }
    pub fn moment_of_inertia(mut self, moment_of_inertia: f32) -> Self {
        self.moment_of_inertia = moment_of_inertia;
        return self;
    }
    pub fn restitution(mut self, restitution: f32) -> Self {
        self.restitution = restitution;
        return self;
    }
    pub fn is_static(mut self) -> Self {
        self.is_static = true;
        return self;
    }
    pub fn shape(mut self, shape: Shape) -> Self {
        self.shape = shape;
        return self;
    }
    pub fn color(mut self, color: Color) -> Self {
        self.color = color;
        return self;
    }
}
