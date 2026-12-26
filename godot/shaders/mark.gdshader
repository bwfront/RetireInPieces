// Markings on the ground: where something hits in a moment, and how far someone's help reaches.
// Every copy is a flat square of 1 x 1, stretched to the size of the marking.
shader_type spatial;
render_mode unshaded, cull_disabled, shadows_disabled, depth_draw_never;

#include "mark.gdshaderinc"
