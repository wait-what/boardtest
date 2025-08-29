#version 100
precision mediump float;

uniform sampler2D tile;
uniform sampler2D tintmap;
uniform sampler2D bg;

uniform vec2 tintmap_size;

varying lowp vec2 uv;

void main() {
    vec2 tile_uv = fract(uv * tintmap_size);
    vec4 tile_color = texture2D(tile, tile_uv);

    vec4 tint_color = texture2D(tintmap, uv);

    vec4 fg = vec4(tile_color.rgb * tint_color.rgb * tint_color.a, tint_color.a);

    vec4 bg_color = texture2D(bg, uv);

    gl_FragColor = vec4(
        fg.rgb + (1.0 - fg.a) * bg_color.rgb,
        fg.a + (1.0 - fg.a) * bg_color.a
    );
}
