use super::{Options, Setting};
use crate::device::Device;

#[test]
fn everything_survives_saving() {
    let mut options = Options::default();
    options.change(Setting::Music, -1);
    options.change(Setting::Window, -1);
    options.change(Setting::Language, 1);
    options.set_share(Setting::Shake, 0.0);
    let mut loaded = Options::default();
    for setting in Setting::ALL {
        loaded.read(setting, &options.write(setting));
    }
    assert_eq!(loaded, options);
    assert_eq!(loaded.get(Setting::Music), 90);
    assert_eq!(loaded.choice(Setting::Window), "fullscreen");
}

#[test]
fn broken_files_change_nothing() {
    let mut options = Options::default();
    options.read(Setting::Window, "sideways");
    options.read(Setting::Master, "loud");
    assert_eq!(options, Options::default());
    options.read(Setting::Master, "250");
    options.read(Setting::Scale, "3");
    assert_eq!(options.get(Setting::Master), 100);
    assert_eq!(options.get(Setting::Scale), 50);
}

#[test]
fn percentages_stay_in_their_range() {
    let mut options = Options::default();
    for _ in 0..30 {
        options.change(Setting::Scale, -1);
        options.change(Setting::Effects, -1);
    }
    assert_eq!(options.get(Setting::Scale), 50);
    assert_eq!(options.get(Setting::Effects), 0);
    options.set_share(Setting::Effects, 0.68);
    assert_eq!(options.get(Setting::Effects), 70);
}

#[test]
fn the_icon_style_never_hides_the_keyboard() {
    let mut options = Options::default();
    assert_eq!(options.icons(Device::PlayStation), Device::PlayStation);
    options.change(Setting::Icons, 1);
    assert_eq!(options.icons(Device::PlayStation), Device::Xbox);
    assert_eq!(options.icons(Device::Keyboard), Device::Keyboard);
}

/// These keys are put together from parts, so the guard cannot see them.
#[test]
fn every_setting_has_texts() {
    for texts in [
        include_str!("../../../../godot/translations/en.po"),
        include_str!("../../../../godot/translations/de.po"),
    ] {
        for setting in Setting::ALL {
            let id = setting.id();
            let choices = setting.choices().iter();
            let mut keys: Vec<_> = choices.map(|name| format!("options.{id}.{name}")).collect();
            keys.extend([format!("options.{id}"), format!("options.{id}.text")]);
            for key in keys {
                assert!(texts.contains(&format!("\"{key}\"")), "{key}");
            }
        }
    }
}
