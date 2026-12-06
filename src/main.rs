extern crate nalgebra as na;

mod simulation;
mod objects;
mod maths;

use objects::{Shape, Object};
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
        //.circle_boundary(Vector2::<f32>::new(0.0, 50.0), 50.0)
        .build();

    let mut render_timer = TimeManager::initialize();
    let mut accumulator = 0.0;

    sim.add_object(Object::basic(
        Pose::new(Vector2::new(0.0, 35.0), 0.0),
        100000.0,
        false,
            Shape::ConvexPolygon{ vertices: vec![Vector2::new(-3.0, -3.0), Vector2::new(3.0, -3.0), Vector2::new(3.0, 3.0), Vector2::new(-3.0, 3.0)]}));

    while !handles.window_should_close() {
        
        accumulator += render_timer.delta().as_secs_f32();

        if accumulator % (1.0 / 120.0) < render_timer.delta().as_secs_f32() {
            if handles.is_mouse_pressed(MouseButton::MOUSE_BUTTON_RIGHT)// && accumulator % 0.33 < render_timer.delta().as_secs_f32() 
            {
                let mass = rand::rng().random_range(1.0..10.0);
                let mouse = sim.window().screen_to_simulation(handles.get_mouse_position());
                sim.add_object(Object::basic(
                    Pose::new(mouse, 0.0),
                    1.0,
                    false,
                    Shape::ConvexPolygon{ vertices: vec![Vector2::new(-3.0, -3.0), Vector2::new(3.0, -3.0), Vector2::new(3.0, 3.0), Vector2::new(-3.0, 3.0), Vector2::new(-5.0, 0.0)] }));
            }
            if handles.is_mouse_pressed(MouseButton::MOUSE_BUTTON_LEFT)// && accumulator % 0.33 < render_timer.delta().as_secs_f32() 
            {
                let mass = rand::rng().random_range(1.0..10.0);
                let mouse = sim.window().screen_to_simulation(handles.get_mouse_position());
                sim.add_object(Object::basic(
                    Pose::new(mouse, 0.0),
                    1.0,
                    false,
                    Shape::Circle{ radius: 3.0 }));
            }
            sim.update(&handles); 
                 
        }
        render_timer.update();
        {
            let mouse = handles.get_mouse_position();
            let mut draw = handles.begin_drawing();
            draw.clear_background(Color::WHITE);
            draw.draw_simulation(&sim);
            draw.draw_fps(10, 10);
            //draw.draw_text(format!("{:?}", sim.window().screen_to_simulation(mouse)).as_str(), mouse.x as i32, mouse.y as i32, 20, Color::GREEN); 
        }   
    }
}
