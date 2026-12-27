use hal::light::{Brightness, DimmableLight};

use crate::bench::{Image, Setup, GENERAL_CONF, SETTINGS_CONF};

#[test]
fn a_setting_changed_with_the_controls_is_kept_on_the_card_and_after_a_restart() {
    let image = Image::start(Setup::default().with_file(GENERAL_CONF, "time_zone = UTC0\napps = alarm, weather, radar\n"));
    image.click_wheel();
    assert_eq!(image.screen_line("front").as_deref(), Some("front system"));
    assert_eq!(image.screen_line("setting").as_deref(), Some("setting Backlight 10 s"));
    image.turn_wheel(3);
    image.press_long_button();
    assert_eq!(image.screen_line("setting").as_deref(), Some("setting Backlight 30 s *"));
    assert!(image.file(SETTINGS_CONF).is_some_and(|conf| conf.contains("backlight = 30s")), "{:?}", image.file(SETTINGS_CONF));

    let restarted = image.restart();
    restarted.click_wheel();
    assert_eq!(restarted.screen_line("setting").as_deref(), Some("setting Backlight 30 s"));
}

#[test]
fn the_backlight_brightness_is_seen_at_once_and_kept_after_a_restart() {
    let image = Image::start(Setup::default().with_file(GENERAL_CONF, "time_zone = UTC0\napps = alarm\n"));
    image.click_wheel();
    image.turn_wheel(2);
    image.press_long_button();
    image.turn_wheel(-35);
    assert_eq!(image.front_light.brightness(), Brightness::tenths_of_percent(3));
    image.press_long_button();
    assert!(image.file(SETTINGS_CONF).is_some_and(|conf| conf.contains("backlight_brightness = 0.3%")), "{:?}", image.file(SETTINGS_CONF));
    let restarted = image.restart();
    restarted.turn_wheel(1);
    assert_eq!(restarted.front_light.brightness(), Brightness::tenths_of_percent(3));
}

#[test]
fn the_look_chosen_is_kept_after_a_restart() {
    let image = Image::start(Setup::default().with_file(GENERAL_CONF, "time_zone = UTC0\napps = alarm\n"));
    image.click_wheel();
    image.turn_wheel(4);
    image.press_long_button();
    assert!(image.file(SETTINGS_CONF).is_some_and(|conf| conf.contains("look = minimal")), "{:?}", image.file(SETTINGS_CONF));
    let restarted = image.restart();
    restarted.click_wheel();
    restarted.turn_wheel(4);
    assert!(restarted.screen_lines("setting").contains(&"setting Look minimal *".to_owned()));
}
