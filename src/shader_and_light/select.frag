#version 100
precision lowp float;

varying vec2 uv;
uniform sampler2D Texture;
uniform float select_threshold;
uniform vec3 edge_color;
uniform mediump int selected;

void main() {
    vec4 tex_color = texture2D(Texture, uv);

    if (selected == 1 && (
        uv.x <= select_threshold ||
        uv.x >= (1.0 - select_threshold) ||
        uv.y <= select_threshold ||
        uv.y >= (1.0 - select_threshold))) {

        gl_FragColor = vec4(edge_color, tex_color.a);
    } else {
        gl_FragColor = tex_color;
    }
}