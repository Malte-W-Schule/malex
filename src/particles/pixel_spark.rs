


/// # Pixel Spark
///
/// - `x`: x coordinate
/// - `y`: y coordinate
/// - `vx`: x velocity
/// - `vy`: y velocity
/// - `size`: pixel size
/// - `life`: remaining lifetime
/// - `max_life`: starting lifetime
/// - `color`: color
/// ___
/// # How to use:
/// ## create:
/// ```rust
/// let sparks = Vec<PixelSpark>;
/// let spark = PixelSpark {
///             x: origin_x,
///             y: origin_y,
///             vx: angle.cos() * speed,
///             vy: angle.sin() * speed - 90.0,
///             size: rand::gen_range(6.0, 14.0),
///             life: max_life,
///             max_life,
///             color: col,
///  }
/// sparks.push(spark);
/// ```
pub struct PixelSpark {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    size: f32,
    life: f32,
    max_life: f32,
    color: Color,
}

impl PixelSpark {
    pub fn update(&mut self){

    }
    
    pub fn draw(&mut self){

    }

}