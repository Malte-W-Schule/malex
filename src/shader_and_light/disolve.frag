#version 100
precision lowp float;

varying vec2 uv; //0.0 = 0 ;; 1.0 = 100
uniform sampler2D Texture;
uniform float disolve_progress; // 0.0 = sichtbar, 1.0 = unsichtbar

uniform float noise_scale;
uniform float noise_strength;
uniform float hole_rarity;
uniform vec3 edge_color;

// random
float hash(vec2 p) {
    return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453123);
}
float noise(vec2 p) {
    vec2 i = floor(p);
    vec2 f = fract(p);
    vec2 u = f * f *(3.0 - 2.0 * f);

    return mix(
        mix(hash(i + vec2(0.0, 0.0)), hash(i + vec2(1.0, 0.0)), u.x),
        mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), u.x),
        u.y
    );
}

void main() {
    vec4 tex_color = texture2D(Texture, uv); // vec4 : r g b a

    //diff zu mitte
    vec2 diff = uv - vec2(0.5, 0.5);

    // desolves von corners/außen, nach innen
    // mitte ist 0.5,0.5 also alles was weit weg davon ist 0.0,0.0 sollte als ersets,
    // distance
    // uv current cordinate
    float dist = distance(uv, vec2(0.5, 0.5));
    //  quadrierte distance
    float max_dist = 0.5;
    float point_dist = dot(diff, diff) / max_dist;
    // add noise
    float n = noise(uv * noise_scale) * noise_strength;

    float spike_noise = noise(uv * 14.0);
    float rare_holes = smoothstep(hole_rarity, hole_rarity + 0.05, spike_noise) * 0.9;

    point_dist += n + rare_holes;


    float threshold = (1.0 - disolve_progress) * (1.0 + noise_strength);

    // poing distance > als threshold
    if (point_dist > threshold) {
        discard;
    }

    if (point_dist > threshold - 0.06 && disolve_progress > 0.0) {
        gl_FragColor = vec4(edge_color, tex_color.a); // Orange
    } else {
        gl_FragColor = tex_color;
    }
}