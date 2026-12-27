use core::fmt;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::lighting::Level;
use crate::shared::Shared;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BacklightDuration {
    FiveSeconds,
    #[default]
    TenSeconds,
    ThirtySeconds,
    Always,
}

impl BacklightDuration {
    pub const ALL: [Self; 4] = [Self::FiveSeconds, Self::TenSeconds, Self::ThirtySeconds, Self::Always];

    pub fn duration(self) -> Option<Duration> {
        match self {
            Self::FiveSeconds => Some(Duration::from_secs(5)),
            Self::TenSeconds => Some(Duration::from_secs(10)),
            Self::ThirtySeconds => Some(Duration::from_secs(30)),
            Self::Always => None,
        }
    }

    pub fn next(self) -> Self {
        following(&Self::ALL, self)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ReadingLamp {
    #[default]
    Off,
    TenPercent,
    ThirtyPercent,
    FiftyPercent,
    Full,
}

impl ReadingLamp {
    pub const ALL: [Self; 5] = [Self::Off, Self::TenPercent, Self::ThirtyPercent, Self::FiftyPercent, Self::Full];

    pub fn level(self) -> Level {
        Level::percent(match self {
            Self::Off => 0,
            Self::TenPercent => 10,
            Self::ThirtyPercent => 30,
            Self::FiftyPercent => 50,
            Self::Full => 100,
        })
    }

    pub fn next(self) -> Self {
        following(&Self::ALL, self)
    }
}

/// How bright the backlight is while it is on. At 0 %, the screen stays dark.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct BacklightBrightness {
    tenths_of_percent: u16,
}

impl BacklightBrightness {
    const FULL: u16 = 1000;

    pub const fn percent(percent: u8) -> Self {
        Self::tenths_of_percent(percent as u16 * 10)
    }

    pub const fn tenths_of_percent(tenths: u16) -> Self {
        Self { tenths_of_percent: if tenths > Self::FULL { Self::FULL } else { tenths } }
    }

    pub fn level(self) -> Level {
        Level::tenths_of_percent(self.tenths_of_percent)
    }

    pub fn turned_by(self, steps: i32) -> Self {
        (0..steps.unsigned_abs().min(100)).fold(self, |brightness, _| if steps > 0 { brightness.brighter() } else { brightness.dimmer() })
    }

    /// The dimmer the light, the finer the steps, because the eye sees small changes in a
    /// dim light: 0.1 % up to 2 %, 1 % up to 20 %, then 5 %.
    fn brighter(self) -> Self {
        let step = match self.tenths_of_percent {
            0..20 => 1,
            20..200 => 10,
            _ => 50,
        };
        Self::tenths_of_percent((self.tenths_of_percent / step + 1) * step)
    }

    fn dimmer(self) -> Self {
        let step = match self.tenths_of_percent {
            0..=20 => 1,
            21..=200 => 10,
            _ => 50,
        };
        Self::tenths_of_percent(self.tenths_of_percent.div_ceil(step).saturating_sub(1) * step)
    }
}

impl fmt::Display for BacklightBrightness {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match (self.tenths_of_percent / 10, self.tenths_of_percent % 10) {
            (percent, 0) => write!(f, "{percent}%"),
            (percent, tenths) => write!(f, "{percent}.{tenths}%"),
        }
    }
}

/// Enough to read the screen in the dark, not enough to light the room.
impl Default for BacklightBrightness {
    fn default() -> Self {
        Self::percent(20)
    }
}

/// How much the screens show. `Minimal` keeps to the time, or to one thing at a time.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Look {
    #[default]
    Full,
    Minimal,
}

impl Look {
    pub const ALL: [Self; 2] = [Self::Full, Self::Minimal];

    pub fn next(self) -> Self {
        following(&Self::ALL, self)
    }
}

fn following<T: Copy + PartialEq>(all: &[T], choice: T) -> T {
    let after = all.iter().skip_while(|&&c| c != choice).nth(1);
    after.or(all.first()).copied().unwrap_or(choice)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SettingsRecord {
    pub backlight: BacklightDuration,
    pub backlight_brightness: BacklightBrightness,
    pub reading_lamp: ReadingLamp,
    pub look: Look,
}

pub trait SettingsStore: Send {
    fn load(&mut self) -> Option<SettingsRecord>;
    fn save(&mut self, record: &SettingsRecord);
}

#[derive(Clone)]
pub struct Settings {
    record: Shared<SettingsRecord>,
    store: Arc<Mutex<Box<dyn SettingsStore>>>,
}

impl Settings {
    pub fn load(mut store: Box<dyn SettingsStore>) -> Self {
        let record = store.load().unwrap_or_default();
        Self { record: Shared::new(record), store: Arc::new(Mutex::new(store)) }
    }

    pub fn backlight(&self) -> BacklightDuration {
        self.record.get().backlight
    }

    pub fn reading_lamp(&self) -> ReadingLamp {
        self.record.get().reading_lamp
    }

    pub fn backlight_brightness(&self) -> BacklightBrightness {
        self.record.get().backlight_brightness
    }

    /// Shows at once, but is kept only by `keep`: a turn of the wheel is many changes.
    pub fn try_backlight_brightness(&self, brightness: BacklightBrightness) {
        self.record.update(|record| record.backlight_brightness = brightness);
    }

    pub fn look(&self) -> Look {
        self.record.get().look
    }

    pub fn choose_next_backlight(&self) {
        self.change(|record| record.backlight = record.backlight.next());
    }

    pub fn choose_next_look(&self) {
        self.change(|record| record.look = record.look.next());
    }

    pub fn choose_next_reading_lamp(&self) {
        self.change(|record| record.reading_lamp = record.reading_lamp.next());
    }

    fn change(&self, change: impl FnOnce(&mut SettingsRecord)) {
        self.record.update(change);
        self.keep();
    }

    pub fn keep(&self) {
        let record = self.record.get();
        match self.store.lock() {
            Ok(mut store) => store.save(&record),
            Err(poisoned) => poisoned.into_inner().save(&record),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, Default)]
    struct FakeSettingsStore {
        kept: Arc<Mutex<Option<SettingsRecord>>>,
    }

    impl SettingsStore for FakeSettingsStore {
        fn load(&mut self) -> Option<SettingsRecord> {
            *self.kept.lock().unwrap()
        }
        fn save(&mut self, record: &SettingsRecord) {
            *self.kept.lock().unwrap() = Some(*record);
        }
    }

    #[test]
    fn a_device_that_kept_nothing_starts_on_the_defaults() {
        let settings = Settings::load(Box::new(FakeSettingsStore::default()));
        assert_eq!(settings.backlight(), BacklightDuration::TenSeconds);
        assert_eq!(settings.backlight_brightness(), BacklightBrightness::percent(20));
        assert_eq!(settings.reading_lamp(), ReadingLamp::Off);
        assert_eq!(settings.look(), Look::Full);
    }

    #[test]
    fn every_change_is_kept_and_comes_back_on_the_next_load() {
        let store = FakeSettingsStore::default();
        let settings = Settings::load(Box::new(store.clone()));
        settings.choose_next_backlight();
        settings.choose_next_reading_lamp();
        settings.choose_next_look();

        let reloaded = Settings::load(Box::new(store));
        assert_eq!(reloaded.backlight(), BacklightDuration::ThirtySeconds);
        assert_eq!(reloaded.reading_lamp(), ReadingLamp::TenPercent);
        assert_eq!(reloaded.look(), Look::Minimal);
    }

    #[test]
    fn the_brightness_goes_from_0_to_100_percent_in_finer_steps_when_dim() {
        let mut brightness = BacklightBrightness::percent(0);
        let mut seen = vec![brightness];
        while brightness < BacklightBrightness::percent(100) {
            brightness = brightness.turned_by(1);
            seen.push(brightness);
        }
        let tenths = (0..20).chain((20..200).step_by(10)).chain((200..=1000).step_by(50));
        assert_eq!(seen, tenths.map(BacklightBrightness::tenths_of_percent).collect::<Vec<_>>());
        let back: Vec<_> = (0..seen.len() as i32).map(|n| brightness.turned_by(-n)).collect();
        assert!(back.iter().eq(seen.iter().rev()));
        assert_eq!(brightness.turned_by(3), BacklightBrightness::percent(100));
        assert_eq!(brightness.turned_by(-1000), BacklightBrightness::percent(0));
        assert_eq!(BacklightBrightness::percent(0).level(), Level::OFF);
    }

    #[test]
    fn a_brightness_between_two_steps_turns_to_the_nearest_one_in_that_direction() {
        assert_eq!(BacklightBrightness::percent(33).turned_by(1), BacklightBrightness::percent(35));
        assert_eq!(BacklightBrightness::percent(33).turned_by(-1), BacklightBrightness::percent(30));
        assert_eq!(BacklightBrightness::tenths_of_percent(25).turned_by(1), BacklightBrightness::percent(3));
        assert_eq!(BacklightBrightness::tenths_of_percent(25).turned_by(-1), BacklightBrightness::percent(2));
    }

    #[test]
    fn a_brightness_says_its_tenths_only_when_it_has_some() {
        let said = [0, 3, 10, 19, 1000].map(|tenths| BacklightBrightness::tenths_of_percent(tenths).to_string());
        assert_eq!(said, ["0%", "0.3%", "1%", "1.9%", "100%"]);
    }

    #[test]
    fn a_brightness_tried_is_kept_only_when_asked() {
        let store = FakeSettingsStore::default();
        let settings = Settings::load(Box::new(store.clone()));
        settings.try_backlight_brightness(BacklightBrightness::percent(3));
        assert_eq!(settings.backlight_brightness(), BacklightBrightness::percent(3));
        assert_eq!(Settings::load(Box::new(store.clone())).backlight_brightness(), BacklightBrightness::default());
        settings.keep();
        assert_eq!(Settings::load(Box::new(store)).backlight_brightness(), BacklightBrightness::percent(3));
    }

    #[test]
    fn the_backlight_choices_come_round_again() {
        let mut duration = BacklightDuration::FiveSeconds;
        let mut seen = vec![duration];
        for _ in 0..4 {
            duration = duration.next();
            seen.push(duration);
        }
        assert_eq!(
            seen,
            [
                BacklightDuration::FiveSeconds,
                BacklightDuration::TenSeconds,
                BacklightDuration::ThirtySeconds,
                BacklightDuration::Always,
                BacklightDuration::FiveSeconds,
            ]
        );
    }

    #[test]
    fn the_reading_lamp_goes_through_its_levels_and_back_to_off() {
        let mut lamp = ReadingLamp::Off;
        let mut percents = vec![];
        for _ in 0..6 {
            percents.push(lamp.level().as_percent());
            lamp = lamp.next();
        }
        assert_eq!(percents, [0, 10, 30, 50, 100, 0]);
    }
}
