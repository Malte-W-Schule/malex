#version 100
precision lowp float;

varying vec2 uv;
uniform sampler2D Texture;
uniform float progress; // 0.0 = sichtbar, 1.0 = komplett weg

// Einfache Pseudo-Zufallsfunktion pro Koordinate
float hash(vec2 p) {
    return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453123);
}

// Weiches 2D-Noise (für organische Löcher statt Pixel-Rauschen)
float noise(vec2 p) {
    vec2 i = floor(p);
    vec2 f = fract(p);
    vec2 u = f * f * (3.0 - 2.0 * f);

    return mix(
        mix(hash(i + vec2(0.0, 0.0)), hash(i + vec2(1.0, 0.0)), u.x),
        mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), u.x),
        u.y
    );
}

void main() {
    vec4 tex_color = texture2D(Texture, uv);

    // Skalierung (20.0) bestimmt, wie groß die "Brandlöcher" sind
    float n = hash(floor(uv * 150.0));

    // 1. Pixel schon weggelöst -> komplett verwerfen
    if (n < progress) {
        discard;
    }

    // 2. Leuchtender Rand kurz vor dem Auflösen (Breite 0.05)
    if (n < progress + 0.05 && progress > 0.0) {
        gl_FragColor = vec4(1.0, 0.4, 0.0, tex_color.a); // Glühendes Orange
    } else {
        gl_FragColor = tex_color;
    }
}