extern crate nalgebra as na;

mod simulation;
mod objects;
mod maths;

use objects::{Shape, Object, ObjectFactory};
use maths::Pose;
use simulation::{TimeManager, rendering::ObjectDraw};
use na::{Vector2};
use raylib::prelude::*;
use rand::prelude::*;
use raylib::consts::{MouseButton, KeyboardKey};

fn main() {
    let (mut handles, mut sim) = simulation::initialize()
        .title("Simulation")
        .window_size(700, 700)
        .window_scale(10.0, 10.0) // Pixels / Meter
        .window_position(-35.0, 70.0)
        .box_boundary(Vector2::<f32>::new(-35.0, 0.0), Vector2::<f32>::new(70.0, 70.0))
        //.circle_boundary(Vector2::<f32>::new(0.0, 35.0), 35.0)
        .build();

    let mut render_timer = TimeManager::initialize();
    let mut accumulator = 0.0;

    sim.add_object(ObjectFactory::new()
        .position(Pose::new(Vector2::new(0.0, 35.0), 0.0))
        .mass(100.0)
        .shape(Shape::ConvexPolygon{ vertices: vec![Vector2::new(-3.0, -3.0), Vector2::new(3.0, -3.0), Vector2::new(3.0, 3.0), Vector2::new(-3.0, 3.0)]})
        .build());
    sim.add_object(ObjectFactory::new()
        .position(Pose::new(Vector2::new(0.0, 35.0), 0.0))
        .is_static()
        .shape(Shape::Circle{ radius: 15.0 })
        .build());

    while !handles.window_should_close() {
        
        accumulator += render_timer.delta().as_secs_f32();

        if accumulator % (1.0 / 120.0) < render_timer.delta().as_secs_f32() {
            if handles.is_mouse_pressed(MouseButton::MOUSE_BUTTON_RIGHT)// && accumulator % 0.33 < render_timer.delta().as_secs_f32() 
            {
                let mass = rand::rng().random_range(1.0..10.0);
                let mouse = sim.window().screen_to_simulation(handles.get_mouse_position());
                sim.add_object(ObjectFactory::new()
                    .position(Pose::new(mouse, 0.0))
                    .mass(100.0)
                    .restitution(0.0)
                    .shape(Shape::ConvexPolygon{ vertices: vec![Vector2::new(-3.0, -3.0), Vector2::new(3.0, -3.0), Vector2::new(6.0, 0.0), Vector2::new(3.0, 3.0), Vector2::new(-3.0, 3.0), ] })
                    //.is_static()
                    .moment_of_inertia(10.0)
                    .build());
            }
            if handles.is_mouse_down(MouseButton::MOUSE_BUTTON_LEFT)// && accumulator % 0.33 < render_timer.delta().as_secs_f32() 
            {
                let mass = rand::rng().random_range(1.0..10.0);
                let mouse = sim.window().screen_to_simulation(handles.get_mouse_position());
                sim.add_object(ObjectFactory::new()
                    .position(Pose::new(mouse, 0.0))
                    .mass(1.0)
                    .restitution(0.0)
                    .shape(Shape::Circle{ radius: 2.0 })
                    .build());
            }
            sim.update(&handles); 
                 
        }
        render_timer.update();
        {
            let mouse = handles.get_mouse_position();
            let mut draw = handles.begin_drawing();
            draw.clear_background(Color::WHITE);
            draw.draw_simulation(&sim);
            //draw.draw_vector(sim.window(), sim.get_objects()[0].position().linear, sim.get_objects()[0].velocity().linear, 1.5, 0.5);
            draw.draw_fps(10, 10);
        }   
    }
}
