extern crate nalgebra as na;

mod simulation;
mod objects;

use objects::{Circle, RigidConvexBody, Object};
use simulation::{TimeManager, rendering::ObjectDraw};
use na::{Vector2};
use raylib::prelude::*;
use rand::prelude::*;
use rand::prelude::*;
use raylib::consts::{MouseButton, KeyboardKey};

fn main() {
    let (mut handles, mut sim) = simulation::initialize()
        .title("Simulation")
        .window_size(700, 500)
        .window_scale(140.0, 100.0)
        .window_position(-50.0, 100.0)
        .box_boundary(Vector2::<f32>::new(-50.0, 0.0), Vector2::<f32>::new(140.0, 100.0))
        //.circle_boundary(Vector2::<f32>::new(0.0, 50.0), 50.0)
        .build();

    let mut render_timer = TimeManager::initialize();
    let mut accumulator = 0.0;

    sim.add_object(Object::RigidConvexBody(RigidConvexBody::new(
        Vector2::new(15.0, 55.0),
        vec![Vector2::new(-45.0, 30.0), Vector2::new(30.0, -30.0), Vector2::new(40.0, -20.0), Vector2::new(-35.0, 40.0)],
        1.0,
        Color::color_from_hsv(rand::rng().random_range(0.0..360.0), 1.0, 1.0),
        true)));
    sim.add_object(Object::RigidConvexBody(RigidConvexBody::new(
        Vector2::new(70.0, 20.0),
        vec![Vector2::new(10.0, 13.0), Vector2::new(-20.0, -16.0), Vector2::new(-15.0, -17.0), Vector2::new(20.0, 10.0)],
        1.0,
        Color::color_from_hsv(rand::rng().random_range(0.0..360.0), 1.0, 1.0),
        true)));

    while !handles.window_should_close() {
        
        accumulator += render_timer.delta().as_secs_f32();

        if accumulator % (1.0 / 120.0) < render_timer.delta().as_secs_f32() {
            if handles.is_mouse_down(MouseButton::MOUSE_BUTTON_RIGHT) && accumulator % 0.33 < render_timer.delta().as_secs_f32() 
            {
                let mass = rand::rng().random_range(1.0..10.0);
                let mouse = sim.window().screen_to_simulation(handles.get_mouse_position());
                sim.add_object(Object::Circle(Circle::new(
                        mouse,
                        2.5,
                        mass,
                        false)));
            } else if handles.is_mouse_pressed(MouseButton::MOUSE_BUTTON_LEFT)
            {
                let mass = rand::rng().random_range(1.0..10.0);
                let mouse = sim.window().screen_to_simulation(handles.get_mouse_position());
                sim.add_object(Object::RigidConvexBody(RigidConvexBody::new(
                    mouse,
                    vec![Vector2::new(-2.5, -2.5), Vector2::new(2.5, -2.5), Vector2::new(2.5, 2.5), Vector2::new(-2.5, 2.5)],
                    mass,
                    Color::color_from_hsv(rand::rng().random_range(0.0..360.0), 1.0, 1.0),
                    false)));
            }

            sim.update(&handles); 
                 
        }
        render_timer.update();
        {
            let mouse = handles.get_mouse_position();
            let mut draw = handles.begin_drawing();
            draw.clear_background(Color::RAYWHITE);
            draw.draw_simulation(&sim);
            draw.draw_fps(10, 10);
            draw.draw_text(format!("{:?}", sim.window().screen_to_simulation(mouse)).as_str(), mouse.x as i32, mouse.y as i32, 20, Color::GREEN); 
        }   
    }
}
