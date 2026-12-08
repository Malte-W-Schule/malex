#version 100
attribute vec3 position; // Eckpunkt-Position von Macroquad
attribute vec2 texcoord; // Textur-Koordinate (0.0 bis 1.0)

// generiert
// malt einfach nur ein rechteck bzw die positoin aus keine `veränderung` wie wellen

varying lowp vec2 uv;    // "varying" = wird an den Fragment-Shader weitergegeben

uniform mat4 Model;
uniform mat4 Projection;

void main() {
    gl_Position = Projection * Model * vec4(position, 1.0);
    uv = texcoord;
}