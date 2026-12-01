use macroquad::prelude::*;

const VERTEX_SHADER: &str = r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;

varying vec2 uv;

uniform mat4 Model;
uniform mat4 Projection;

void main() {
    gl_Position = Projection * Model * vec4(position, 1.0);
    uv = texcoord;
}
"#;

const PIXEL_FX_FRAGMENT: &str = r#"#version 100
precision lowp float;

varying vec2 uv;
uniform float u_time;

void main() {
    // Auf ein grobes Pixel-Raster quantisieren (z.B. 32x32 Pixel im Feld)
    float grid = 32.0;
    vec2 p_uv = (floor(uv * grid) + 0.5) / grid;
    vec2 centered = p_uv * 2.0 - 1.0;

    float dist = length(centered);
    float pulse = step(0.15, fract(dist * 4.0 - u_time * 2.2));
    float alpha = smoothstep(1.05, 0.25, dist) * 0.45;

    vec3 col = mix(vec3(1.0, 0.25, 0.15), vec3(1.0, 0.85, 0.2), pulse);
    gl_FragColor = vec4(col, alpha);
}
"#;

struct PixelSpark {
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
    fn update(&mut self, dt: f32, floor_y: f32) {
        self.life -= dt;
        self.vy += 650.0 * dt; // Schwerkraft
        self.x += self.vx * dt;
        self.y += self.vy * dt;

        // Einfacher Boden-Bounce für typischen 2D-VFX-Look
        if self.y >= floor_y {
            self.y = floor_y;
            self.vy = -self.vy * 0.45;
            self.vx *= 0.8;
        }
    }

    fn draw(&self, snap: f32) {
        let t = (self.life / self.max_life).clamp(0.0, 1.0);
        // Erste 18% der Lebensdauer hell/weiß aufblitzen (Hit-Flash-Gefühl)
        let col = if t > 0.82 {
            WHITE
        } else {
            Color::new(self.color.r, self.color.g, self.color.b, t)
        };

        let sx = (self.x / snap).floor() * snap;
        let sy = (self.y / snap).floor() * snap;
        let s = (self.size * (0.4 + 0.6 * t) / snap).max(1.0).floor() * snap;

        draw_rectangle(sx, sy, s, s, col);
    }
}

fn spawn_pixel_burst(sparks: &mut Vec<PixelSpark>, origin_x: f32, origin_y: f32) {
    let palette = [
        Color::from_rgba(255, 90, 50, 255),
        Color::from_rgba(255, 200, 50, 255),
        Color::from_rgba(255, 50, 110, 255),
        Color::from_rgba(120, 220, 255, 255),
    ];

    for i in 0..48 {
        let angle = (i as f32 / 48.0) * std::f32::consts::TAU + rand::gen_range(-0.15, 0.15);
        let speed = rand::gen_range(90.0, 380.0);
        let max_life = rand::gen_range(0.35, 0.85);
        let col = palette[i % palette.len()];

        sparks.push(PixelSpark {
            x: origin_x,
            y: origin_y,
            vx: angle.cos() * speed,
            vy: angle.sin() * speed - 90.0,
            size: rand::gen_range(6.0, 14.0),
            life: max_life,
            max_life,
            color: col,
        });
    }
}

#[macroquad::main("Pixel Art VFX")]
async fn main() {
    let material = load_material(
        ShaderSource::Glsl {
            vertex: VERTEX_SHADER,
            fragment: PIXEL_FX_FRAGMENT,
        },
        MaterialParams {
            uniforms: vec![UniformDesc::new("u_time", UniformType::Float1)],
            ..Default::default()
        },
    )
        .unwrap();

    let mut sparks: Vec<PixelSpark> = Vec::new();
    spawn_pixel_burst(&mut sparks, 400.0, 260.0);

    loop {
        let dt = get_frame_time();
        let floor_y = screen_height() - 60.0;

        if is_mouse_button_pressed(MouseButton::Left) || is_key_pressed(KeyCode::Space) {
            let (mx, my) = mouse_position();
            spawn_pixel_burst(&mut sparks, mx, my);
        }

        for s in &mut sparks {
            s.update(dt, floor_y);
        }
        sparks.retain(|s| s.life > 0.0);

        clear_background(Color::from_rgba(16, 18, 28, 255));

        // Bodenlinie
        draw_rectangle(0.0, floor_y + 8.0, screen_width(), 52.0, Color::from_rgba(32, 36, 54, 255));

        // Gerasterter Shader-Effekt als Fläche
        material.set_uniform("u_time", get_time() as f32);
        gl_use_material(&material);
        draw_rectangle(240.0, 120.0, 320.0, 320.0, WHITE);
        gl_use_default_material();

        // Pixel-Funken mit 4px-Raster-Snapping zeichnen
        for s in &sparks {
            s.draw(4.0);
        }

        draw_text("Linksklick oder SPACE: Pixel-Burst", 20.0, 32.0, 24.0, LIGHTGRAY);

        next_frame().await;
    }
}