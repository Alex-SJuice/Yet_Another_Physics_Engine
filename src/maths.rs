use na::{Vector2, Rotation2};

#[derive(Debug, Copy, Clone)]
pub struct Pose {
    pub linear: Vector2<f32>,
    pub angular: f32,
}

impl Pose {
    pub fn new(linear: Vector2<f32>, angular: f32) -> Pose {
        Pose {
            linear,
            angular,
        }
    }
    pub fn zeros() -> Pose { Pose::new(Vector2::<f32>::zeros(), 0.0) }
}

pub fn normal(a: Vector2<f32>, b: Vector2<f32>) -> Vector2<f32> {
    let mut vector = b - a;
    vector = Rotation2::new(std::f32::consts::FRAC_PI_2) * vector;
    vector.normalize()
}
