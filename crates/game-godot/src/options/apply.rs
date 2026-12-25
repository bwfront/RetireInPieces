//! Makes the settings real: volumes, window, picture, and language.

use godot::classes::display_server::{VSyncMode, WindowMode};
use godot::classes::viewport::{Msaa, Scaling3DMode};
use godot::classes::{
    AudioServer, DisplayServer, Os, RenderingServer, TranslationServer, WorldEnvironment,
};
use godot::prelude::*;

use super::{Options, Setting};

/// The node of the scene with the sky and the light effects.
const ENVIRONMENT: &str = "Environment1";

fn volume(bus: &str, share: f32) {
    let mut server = AudioServer::singleton();
    let index = server.get_bus_index(bus);
    if index >= 0 {
        // Ears are not linear.
        server.set_bus_volume_linear(index, share * share);
        server.set_bus_mute(index, share <= 0.0);
    }
}

fn window(choice: &str) {
    let mode = match choice {
        "borderless" => WindowMode::FULLSCREEN,
        "fullscreen" => WindowMode::EXCLUSIVE_FULLSCREEN,
        _ => WindowMode::WINDOWED,
    };
    let mut server = DisplayServer::singleton();
    if server.window_get_mode() != mode {
        server.window_set_mode(mode);
    }
}

fn quality(root: &Gd<Node3D>, choice: &str) {
    let (shadows, msaa, rays, corners) = match choice {
        "low" => (2048, Msaa::DISABLED, false, false),
        "medium" => (4096, Msaa::MSAA_2X, false, true),
        _ => (8192, Msaa::MSAA_4X, true, true),
    };
    RenderingServer::singleton().directional_shadow_atlas_set_size(shadows, true);
    if let Some(mut view) = root.get_viewport() {
        view.set_msaa_3d(msaa);
    }
    let sky = root.try_get_node_as::<WorldEnvironment>(ENVIRONMENT);
    if let Some(mut light) = sky.and_then(|node| node.get_environment()) {
        light.set_sdfgi_enabled(rays);
        light.set_ssil_enabled(rays);
        light.set_ssao_enabled(corners);
    }
}

fn scale(root: &Gd<Node3D>, share: f32) {
    if let Some(mut view) = root.get_viewport() {
        view.set_scaling_3d_mode(if share < 1.0 {
            Scaling3DMode::FSR
        } else {
            Scaling3DMode::BILINEAR
        });
        view.set_scaling_3d_scale(share);
    }
}

impl Options {
    /// Applies what is different from `before`. At the start, that are the defaults, so nothing
    /// overrules the project or the command line unless the player has asked for it.
    pub(crate) fn apply(&self, before: &Self, root: &Gd<Node3D>) {
        for setting in Setting::ALL {
            if self.get(setting) == before.get(setting) {
                continue;
            }
            let (share, choice) = (self.share(setting), self.choice(setting));
            match setting {
                Setting::Master => volume("Master", share),
                Setting::Music => volume("Music", share),
                Setting::Effects => volume("Effects", share),
                Setting::Window => window(choice),
                Setting::Vsync => {
                    DisplayServer::singleton().window_set_vsync_mode(if choice == "off" {
                        VSyncMode::DISABLED
                    } else {
                        VSyncMode::ENABLED
                    });
                }
                Setting::Quality => quality(root, choice),
                Setting::Scale => scale(root, share),
                Setting::Language => {
                    let locale = match choice {
                        "auto" => Os::singleton().get_locale_language(),
                        _ => GString::from(choice),
                    };
                    TranslationServer::singleton().set_locale(&locale);
                }
                // Somebody asks for these when they are needed.
                Setting::Shake
                | Setting::Rumble
                | Setting::Icons
                | Setting::Numbers
                | Setting::Amount => {}
            }
        }
    }
}
