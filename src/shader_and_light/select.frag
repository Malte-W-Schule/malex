#version 100
precision lowp float;

varying vec2 uv; //0.0 = 0 ;; 1.0 = 100
uniform sampler2D Texture;
uniform float select_threshold; // [0.0-1.0] (spielraum wie breit ramen sein soll (0.0, 1 pixel...)


uniform vec3 edge_color;

void main() {
    vec4 tex_color = texture2D(Texture, uv); // vec4 : r g b a

    if (uv.x <= select_threshold ||
        uv.x >= (1.0 - select_threshold) ||
        uv.y <= select_threshold ||
        uv.y >= (1.0 - select_threshold)) {

        gl_FragColor = vec4(edge_color, tex_color.a); // Orange
    } else {
        gl_FragColor = tex_color;
    }
}