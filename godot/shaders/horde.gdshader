// Moves the limbs of whole hordes. Which limb a corner belongs to and where the limb turns comes with
// the mesh, and what the enemy is doing comes with every copy. See tools/models/puppet.py and
// crates/game-godot/src/horde/puppets.rs.
shader_type spatial;

// How the body moves: 0 rolls, 1 walks, 2 flies.
uniform int gait = 0;
// How far a limb swings at full speed, in radians.
uniform float stride = 0.75;
// How far the weapon is raised before the attack, in radians. Negative values lower it.
uniform float raise = 1.3;

varying vec3 paint;
varying vec2 surface;
varying float glow;
varying float hit;
varying vec4 tint;

const float LEG_LEFT = 1.0;
const float LEG_RIGHT = 2.0;
const float WHEEL = 3.0;
const float WING_LEFT = 4.0;
const float WING_RIGHT = 5.0;
const float WEAPON = 6.0;
const float ROTOR = 7.0;
const float HEAD = 8.0;
const float SPEAKER = 9.0;
const float TAIL = 10.0;
const float ARM_LEFT = 11.0;
const float ARM_RIGHT = 12.0;

mat3 around_x(float angle) {
	float s = sin(angle);
	float c = cos(angle);
	return mat3(vec3(1.0, 0.0, 0.0), vec3(0.0, c, s), vec3(0.0, -s, c));
}

mat3 around_y(float angle) {
	float s = sin(angle);
	float c = cos(angle);
	return mat3(vec3(c, 0.0, -s), vec3(0.0, 1.0, 0.0), vec3(s, 0.0, c));
}

mat3 around_z(float angle) {
	float s = sin(angle);
	float c = cos(angle);
	return mat3(vec3(c, s, 0.0), vec3(-s, c, 0.0), vec3(0.0, 0.0, 1.0));
}

bool is(float limb, float which) {
	return abs(limb - which) < 0.5;
}

void vertex() {
	float limb = CUSTOM0.x;
	vec3 joint = CUSTOM0.yzw;
	paint = CUSTOM1.rgb;
	glow = CUSTOM1.a;
	surface = UV;
	tint = COLOR;
	// The phase of the steps from 0 to 1, how fast it moves from 0 to 1, what it is up to, and how
	// fresh the last hit is.
	float cycle = INSTANCE_CUSTOM.x * TAU;
	float speed = INSTANCE_CUSTOM.y;
	float act = INSTANCE_CUSTOM.z;
	hit = INSTANCE_CUSTOM.w;
	float windup = clamp(act, 0.0, 1.0);
	float rush = clamp(act - 1.0, 0.0, 1.0);
	float dazed = clamp(-act, 0.0, 1.0);
	// Raising takes the time of the warning, and then everything happens at once.
	float raised = windup * windup * (3.0 - 2.0 * windup) * (1.0 - rush);
	float shiver = sin(TIME * 55.0 + joint.x) * windup * (1.0 - rush);
	float moment = TIME + float(INSTANCE_ID) * 0.37;

	mat3 turn = mat3(1.0);
	float swell = 1.0;
	if (is(limb, LEG_LEFT) || is(limb, ARM_RIGHT)) {
		turn = around_x(sin(cycle) * stride * speed);
	} else if (is(limb, LEG_RIGHT) || is(limb, ARM_LEFT)) {
		turn = around_x(-sin(cycle) * stride * speed);
	} else if (is(limb, WHEEL)) {
		turn = around_x(cycle * 2.0 + rush * TIME * 40.0);
	} else if (is(limb, WING_LEFT) || is(limb, WING_RIGHT)) {
		float side = is(limb, WING_RIGHT) ? 1.0 : -1.0;
		turn = around_z(side * (0.25 + 0.85 * sin(moment * mix(16.0, 24.0, speed))));
	} else if (is(limb, WEAPON)) {
		turn = around_x(-raise * raised + 0.9 * sign(raise) * rush + shiver * 0.06);
	} else if (is(limb, ROTOR)) {
		turn = around_y(moment * (dazed > 0.0 ? 3.0 : 31.0));
	} else if (is(limb, HEAD)) {
		float nod = gait == 0 ? 0.0 : sin(cycle * 2.0) * 0.09 * speed;
		turn = around_x(nod - raised * 0.35) * around_y(dazed * sin(moment * 7.0) * 0.7);
	} else if (is(limb, SPEAKER)) {
		// As fast as the music: a hundred and twenty beats per minute.
		swell = 1.0 + 0.3 * pow(1.0 - fract(TIME * 2.0), 4.0);
	} else if (is(limb, TAIL)) {
		turn = around_y(sin(moment * mix(9.0, 26.0, windup)) * 0.7);
	}
	vec3 place = joint + turn * ((VERTEX - joint) * swell);
	vec3 normal = turn * NORMAL;

	// The whole body.
	mat3 body = mat3(1.0);
	float lift = 0.0;
	if (gait == 1) {
		lift = abs(sin(cycle)) * 0.09 * speed;
		body = around_z(sin(cycle) * 0.06 * speed) * around_x(0.1 * speed);
	} else if (gait == 2) {
		lift = sin(moment * 3.1) * 0.12;
		body = around_x(0.22 * speed);
	} else {
		lift = abs(sin(cycle * 3.0)) * 0.025 * speed;
	}
	// Leans back to take aim, throws itself forward, and staggers afterwards.
	body = body * around_x(-0.24 * raised + 0.2 * rush);
	body = body * around_z(dazed * sin(moment * 5.0) * 0.13);
	place = body * place;
	normal = body * normal;
	vec3 squash = vec3(1.0 + 0.07 * raised, 1.0 - 0.1 * raised, 1.0 + 0.05 * raised);
	squash *= 1.0 + 0.1 * hit;
	place = place * squash + vec3(shiver * 0.018, lift, 0.0);
	VERTEX = place;
	NORMAL = normalize(normal);
}

void fragment() {
	// Whatever is special shines at its edges, so it stands out in a crowd.
	float edge = pow(1.0 - clamp(dot(NORMAL, VIEW), 0.0, 1.0), 2.0);
	vec3 color = mix(paint, paint * 0.45 + tint.rgb * 0.55, tint.a * 0.6);
	ALBEDO = mix(color, vec3(1.0), hit * 0.35);
	ROUGHNESS = surface.x;
	METALLIC = surface.y;
	EMISSION = paint * glow + tint.rgb * tint.a * (0.15 + 1.5 * edge) + vec3(1.0, 0.93, 0.8) * hit * 0.22;
}
