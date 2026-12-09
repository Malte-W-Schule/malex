use macroquad::prelude::*;

pub struct ImageBuffer {
    image: Image,
    texture: Texture2D,
}

impl ImageBuffer {
    pub fn new(width: u16, height: u16) -> Self {
        let image = Image::gen_image_color(width, height, BLACK);
        let texture = Texture2D::from_image(&image);

        Self { image, texture }
    }

    /// puffer = black
    pub fn clear(&mut self) {
        self.image.bytes.fill(0);
    }

    /// Adds to current color ( 1.0 || 255)
    pub fn _add_set_pixel(&mut self, x: u32, y: u32, color: Color) {
        if x >= self.image.width() as u32 || y >= self.image.height() as u32 {
            return; // Out-of-bounds Schutz
        }

        let current = self.image.get_pixel(x, y);
        let new_color = Color::new(
            (current.r + color.r).min(1.0),
            (current.g + color.g).min(1.0),
            (current.b + color.b).min(1.0),
            (current.a + color.a).min(1.0),
        );

        self.image.set_pixel(x, y, new_color);
    }

    /// max(old,new) (per r , g , b )
    pub fn set_max_pixel(&mut self, x: u32, y: u32, color: Color) {
        if x >= self.image.width() as u32 || y >= self.image.height() as u32 {
            return;
        }

        let current = self.image.get_pixel(x, y);
        let new_color = Color::new(
            current.r.max(color.r),
            current.g.max(color.g),
            current.b.max(color.b),
            current.a.max(color.a),
        );

        self.image.set_pixel(x, y, new_color);
    }

    pub fn draw(&self) {
        self.texture.update(&self.image);
        draw_texture(&self.texture, 0.0, 0.0, WHITE);
    }
}