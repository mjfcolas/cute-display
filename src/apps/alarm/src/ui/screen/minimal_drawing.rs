use embedded_graphics::pixelcolor::BinaryColor;
use embedded_graphics::prelude::*;
use embedded_graphics::primitives::Rectangle;
use ui::clock_face;
use ui::mark::Mark;
use ui::one_choice::OneChoice;

use super::clock_time;
use super::ui_state::{AlarmUiState, ClockPage, SettingsPage};

/// The time leaves room for the alarm under it.
const TIME_RAISED_BY: i32 = 16;
const LINE_BELOW_CENTRE: i32 = 82;

/// The time and the next alarm, or only the chosen row of the settings.
pub fn draw<D: DrawTarget<Color = BinaryColor>>(state: &AlarmUiState, target: &mut D, area: Rectangle) {
    match state {
        AlarmUiState::Clock(page) => draw_clock(page, target, area),
        AlarmUiState::Settings(page) => draw_settings(page, target, area),
    }
}

fn draw_clock<D: DrawTarget<Color = BinaryColor>>(page: &ClockPage, target: &mut D, area: Rectangle) {
    let time = page.time.map_or_else(|| "--:--".into(), clock_time);
    let centre = area.center();
    let Some(alarm) = &page.short_alarm else {
        clock_face::TIME.draw_centred(target, &time, centre);
        return;
    };
    clock_face::TIME.draw_centred(target, &time, centre - Point::new(0, TIME_RAISED_BY));
    clock_face::LINE.draw_centred(target, alarm, centre + Point::new(0, LINE_BELOW_CENTRE));
}

fn draw_settings<D: DrawTarget<Color = BinaryColor>>(page: &SettingsPage, target: &mut D, area: Rectangle) {
    let rows = || page.days.iter().chain([&page.ringtone]);
    if let Some((row, chosen)) = rows().enumerate().find(|(_, row)| row.mark == Mark::Chosen) {
        OneChoice { name: chosen.name, value: &chosen.value, row, rows: rows().count() }.draw(target, area);
    }
}

#[cfg(test)]
mod tests {
    use domain::calendar::Date;
    use domain::time::{LocalTime, TimeOfDay};
    use forecast::{day_weather, DayForecast, Degrees, HourForecast, Millimetres, Percent, Sky};
    use hal::display::{Frame, HEIGHT, WIDTH};
    use ui_testing::references;

    use super::*;
    use crate::ui::screen::ui_state::SettingRow;

    const AREA: Rectangle = Rectangle::new(Point::new(8, 8), Size::new(382, 224));
    const CHOSEN_DAY: usize = 2;

    fn saturday() -> Date {
        Date::new(2026, 9, 26).unwrap()
    }

    fn clock_state(today: Option<DayForecast>, hours: Vec<HourForecast>) -> AlarmUiState {
        AlarmUiState::Clock(ClockPage {
            date: "Wednesday 30 September".into(),
            time: TimeOfDay::new(23, 59),
            today,
            hours,
            alarm: "Alarm tomorrow at 08:30".into(),
            short_alarm: Some("08:30 WEDNESDAY".into()),
            hint: "long: snooze 9 min   hold yellow and long: stop".into(),
        })
    }

    fn clock_state_without_forecast() -> AlarmUiState {
        clock_state(None, vec![])
    }

    fn clock_state_with_forecast() -> AlarmUiState {
        let today = DayForecast {
            date: saturday(),
            sky: Sky::Rain,
            low: Degrees(-12),
            high: Degrees(14),
            rain_chance: Percent::new(90),
            sunrise: TimeOfDay::new(7, 41),
            sunset: TimeOfDay::new(19, 41),
        };
        let seven = LocalTime { date: saturday(), time_of_day: TimeOfDay::new(7, 0).unwrap(), second: 0 }.seconds_since_epoch();
        let hours = (0..day_weather::HOURS_SHOWN as i64)
            .map(|n| HourForecast {
                start: LocalTime::from_seconds_since_epoch(seven + n * 3600),
                sky: Sky::Storm,
                temperature: Degrees(-10),
                rain_chance: Percent::new(80),
                precipitation: Some(Millimetres::from_tenths(12)),
            })
            .collect();
        clock_state(Some(today), hours)
    }

    fn settings_state(value: &str) -> AlarmUiState {
        let row = |name, n| SettingRow { name, value: value.into(), mark: if n == CHOSEN_DAY { Mark::Chosen } else { Mark::Plain } };
        let names = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];
        AlarmUiState::Settings(Box::new(SettingsPage {
            title: "Alarm settings (alarm off)".into(),
            days: core::array::from_fn(|n| row(names[n], n)),
            ringtone: row("Ringtone", names.len()),
            hint: "wheel: ringtone, playing softly   long: done   yellow: cancel",
        }))
    }

    fn render(state: &AlarmUiState) -> Frame {
        let mut frame = Frame::blank();
        draw(state, &mut frame, AREA);
        frame
    }

    fn ink_in(frame: &Frame, area: Rectangle) -> bool {
        area.points().any(|point| frame.is_ink(point.x, point.y))
    }

    #[test]
    fn nothing_is_drawn_outside_the_area() {
        let states = [clock_state_without_forecast(), clock_state_with_forecast(), settings_state("[07]:30"), settings_state("[Singing Bowl]")];
        for state in states {
            let frame = render(&state);
            for x in 0..i32::from(WIDTH) {
                for y in 0..i32::from(HEIGHT) {
                    if frame.is_ink(x, y) {
                        assert!(AREA.contains(Point::new(x, y)), "{state:?}: ink at ({x},{y})");
                    }
                }
            }
        }
    }

    #[test]
    fn the_clock_shows_only_the_time_and_the_alarm() {
        assert!(render(&clock_state_with_forecast()) == render(&clock_state_without_forecast()), "no weather");
        let AlarmUiState::Clock(page) = clock_state_without_forecast() else { panic!("not the clock") };
        let alone = render(&AlarmUiState::Clock(ClockPage { short_alarm: None, ..page }));
        let under_the_time = Rectangle::new(Point::new(8, 185), Size::new(382, 47));
        assert!(!ink_in(&alone, under_the_time), "no line without an alarm");
        assert!(ink_in(&render(&clock_state_without_forecast()), under_the_time));
    }

    #[test]
    fn the_clock_looks_as_its_reference() {
        references::check(&render(&clock_state_with_forecast()), env!("CARGO_MANIFEST_DIR"), "clock-minimal");
    }

    #[test]
    fn the_settings_look_as_their_reference() {
        references::check(&render(&settings_state("[07]:30")), env!("CARGO_MANIFEST_DIR"), "settings-minimal");
    }
}
