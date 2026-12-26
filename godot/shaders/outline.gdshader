// The outline of a pensioner: the same part once more, larger, and only where no pensioner is. They
// write a 1 into the stencil buffer. See crates/game-godot/src/figure/standout.rs.
shader_type spatial;
render_mode unshaded, cull_disabled, shadows_disabled, depth_draw_never;
stencil_mode read, compare_not_equal, 1;

uniform vec4 color : source_color = vec4(1.0);
// In meters.
uniform float width = 0.07;
// The box around the part.
uniform vec3 middle = vec3(0.0);
uniform vec3 half_size = vec3(1.0);
// How much closer to the camera it is drawn, as a share of the distance.
uniform float nearness = 1.0;

void vertex() {
	// Every side of the box moves outwards. Along the normals, hard edges would tear open.
	VERTEX += clamp((VERTEX - middle) / half_size, vec3(-1.0), vec3(1.0)) * width;
	Z_CLIP_SCALE = nearness;
}

void fragment() {
	ALBEDO = color.rgb;
	// Transparent things come last, when all parts are in the stencil buffer.
	ALPHA = color.a;
}
