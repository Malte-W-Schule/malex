# What is a Shader?
Runs on the `GPU` (massively parallel for thousands of pixels/vertices at once).

## What is a fragment shader?
- for `color`
- how does it look?
- `waves` change color `white-blue-darkblue`, `transparency`
- runs **once per pixel** on screen
- output: `gl_FragColor` (`vec4`)

## What is a vertex shader?
- vertex: `point/corner` (e.g. 4 corners of a texture/quad)
- `moves` the `object` `image` `texture`
- `waves` that go `up` and `down`
- runs **once per corner**
- output: `gl_Position` (`vec4`)

___

# How to write a frag shader

## Header (Macroquad / GLSL 100)
Always at the very top of the file:
```glsl
#version 100
precision lowp float;
```

## varying
Data passed from `vertex shader` -> `fragment shader` (interpolated per pixel).
`uv` = `0.0`,`0.0` = oben links, `1.0`,`1.0` = unten rechts [`0.0` - `1.0`]
```glsl
varying vec2 uv; // 0.0 = 0% ;; 1.0 = 100%
```

## Uniform
Global variables from `Rust` -> `Shader` (gelten für alle "pixel" im selben Frame):
```glsl
uniform sampler2D Texture;      // das Bild / die Textur selbst
uniform float disolve_progress; // 0.0 = sichtbar, 1.0 = unsichtbar
```

## Vec & Swizzling
Alles ist in `vec`:
- `vec2`: `x`, `y` (oder `u`, `v`)
- `vec3`: `r`, `g`, `b`
- `vec4`: `r`, `g`, `b`, `a`

**Swizzling** (Teile rauspicken oder tauschen):
unteranderem auch benutz in:
https://github.com/Malte-W-Schule/mnemonimov/blob/main/vec_lib/main.asm : zeile 226
```glsl
vec4 col = vec4(1.0, 0.5, 0.0, 1.0);
vec3 rgb = col.rgb;   // nur r, g, b
vec4 swap = col.bgra; // tauscht rot & blau
```

## Important Built-in Functions
- `texture2D(Texture, uv)` -> liest die Farbe (`vec4`) an Position `uv` aus
- `mix(a, b, factor)` -> mischt 2 Werte/Farben (`0.0` = `a`, `1.0` = `b`)
- `smoothstep(min, max, val)` -> weicher Übergang von `0.0` bis `1.0`
- `distance(p1, p2)` -> Abstand zwischen zwei `vec2` (z. B. zur Mitte `vec2(0.5, 0.5)`)
- `fract(x)` -> Nachkommastellen (`3.75` -> `0.75`, gut für Zufall/Wiederholung)
- `floor(x)` -> abrunden (`3.75` -> `3.0`, gut für Pixel-Grid)
- `discard;` -> verwirft den Pixel komplett (macht ihn unsichtbar)
- `dot(a,b)` -> kreuzproduct a.x * b.x + a.y * b.y
- `diff`-> 

## Minimal Example (`main`)
```glsl
#version 100
precision lowp float;

varying vec2 uv;
uniform sampler2D Texture;
uniform float disolve_progress;

void main() {
    vec4 tex_color = texture2D(Texture, uv);

    // Beispiel: von links nach rechts auflösen
    if (uv.x < disolve_progress) {
        discard;
    }

    gl_FragColor = tex_color; // Pflicht-Output!
}
```

## Common GLSL Traps (Fehler vermeiden)
- **Immer Kommazahlen mit Punkt:** `1.0` statt `1` (`float x = 1;` gibt einen Compile-Error!)
- **Semikolon `;` nicht vergessen** am Ende jeder Zeile
- **Alpha beachten:** Bei transparenten PNG-Rändern vorher `if (tex_color.a < 0.1) { discard; }`

___

# How to load in Rust (Macroquad)

## 1. Shader laden
```rust
const VERT: &str = include_str!("shader.vert");
const FRAG: &str = include_str!("shader.frag");

let material = load_material(
    ShaderSource::Glsl { vertex: VERT, fragment: FRAG },
    MaterialParams {
        uniforms: vec![UniformDesc::new("disolve_progress", UniformType::Float1)],
        ..Default::default()
    },
).unwrap();
```

## 2. Im Loop zeichnen
```rust
material.set_uniform("disolve_progress", progress);
gl_use_material(&material);
draw_texture(&tex, x, y, WHITE);
gl_use_default_material(); // Reset für alles danach!
```