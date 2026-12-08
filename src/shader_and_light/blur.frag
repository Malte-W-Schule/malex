#version 100
precision lowp float;

// generiert als beispiel
// einfaches blurr
// 1 2 3
// 4 5 6
// 7 8 9
// -----
// 1+2+3+..+9/n (anzahl) = wert == blurr


varying vec2 uv;           // Interpolierte Position auf der Textur (0.0 .. 1.0)
uniform sampler2D Texture; // Deine hochgeladene Texture2D

void main() {
    vec2 step = vec2(0.002, 0.002); // Abstand zum Nachbarpixel
    vec4 sum = vec4(0.0);

    // 3x3 Nachbar-Texel auslesen und mitteln
    for (int x = -1; x <= 1; x++) {
        for (int y = -1; y <= 1; y++) {
            vec2 offset = vec2(float(x), float(y)) * step;
            sum += texture2D(Texture, uv + offset);
        }
    }

    gl_FragColor = sum / 9.0; // Finale Pixelfarbe setzen
}