// The same markings on top of everything, so a crowd cannot hide them. Only pensioners stay clean: they
// write a 1 into the stencil buffer. See crates/game-godot/src/figure/standout.rs.
shader_type spatial;
render_mode unshaded, cull_disabled, shadows_disabled, depth_draw_never, depth_test_disabled;
stencil_mode read, compare_not_equal, 1;

#include "mark.gdshaderinc"
