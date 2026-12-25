// Markings on the ground: where something hits in a moment, and how far someone's help reaches.
// Every copy is a flat square of 1 x 1, stretched to the size of the marking.
shader_type spatial;
render_mode unshaded, cull_disabled, shadows_disabled, depth_draw_never;

varying vec4 color;
varying vec4 shape;

void vertex() {
	color = COLOR;
	shape = INSTANCE_CUSTOM;
}

// Distance to a line along the square with round ends, in meters. Negative inside.
float capsule(vec2 point, float length_, float radius) {
	point.y -= clamp(point.y, -length_ * 0.5, length_ * 0.5);
	return length(point) - radius;
}

void fragment() {
	// Radius and length in meters, how much is filled from 0 to 1, and the style:
	// 0 warning, 1 waves that run outwards, 2 a calm ring, 3 a shadow.
	float radius = shape.x;
	float line = shape.y;
	float filled = shape.z;
	vec2 size = vec2(radius * 2.0, radius * 2.0 + line);
	vec2 point = (UV - 0.5) * size;
	float gap = capsule(point, line, radius);
	float soft = max(fwidth(gap), 0.01);
	float inside = 1.0 - smoothstep(-soft, 0.0, gap);
	float alpha = 0.0;
	if (shape.w < 0.5) {
		float border = smoothstep(-0.16 - soft, -0.16, gap);
		float fill;
		if (line > 0.01) {
			// Runs ahead, with arrows that show where to.
			float along = (0.5 - UV.y) * size.y;
			float reached = step(along, mix(-size.y * 0.5, size.y * 0.5, filled));
			float arrows = step(0.55, fract((along - abs(point.x) * 0.8) / 1.6 - TIME * 2.0));
			fill = 0.2 + 0.3 * reached + 0.18 * arrows;
		} else {
			fill = 0.2 + 0.45 * step(length(point), radius * filled);
		}
		float hurry = 0.85 + 0.15 * sin(TIME * mix(10.0, 45.0, filled));
		alpha = inside * max(fill, border) * hurry;
	} else if (shape.w < 1.5) {
		float share = length(point) / radius;
		float wave = fract(share * 2.0 - TIME);
		alpha = inside * (smoothstep(0.8, 1.0, wave) * (1.0 - share * 0.6) + 0.07);
		alpha = max(alpha, inside * smoothstep(-0.12 - soft, -0.12, gap) * 0.8);
	} else if (shape.w < 2.5) {
		float ring = smoothstep(-0.14 - soft, -0.14, gap);
		float dash = step(0.35, fract(atan(point.y, point.x) / TAU * 12.0 + TIME * 0.25));
		alpha = inside * max(ring * dash, 0.12 + 0.12 * filled);
	} else {
		alpha = inside * (1.0 - smoothstep(-radius, 0.0, gap) * 0.7);
	}
	ALBEDO = color.rgb;
	ALPHA = clamp(alpha * color.a, 0.0, 1.0);
}
