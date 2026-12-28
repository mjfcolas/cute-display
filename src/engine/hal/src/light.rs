use crate::Fault;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Brightness {
    tenths_of_percent: u16,
}

impl Brightness {
    pub const OFF: Self = Self::tenths_of_percent(0);
    pub const FULL: Self = Self::percent(100);

    pub const fn percent(percent: u8) -> Self {
        Self::tenths_of_percent(percent as u16 * 10)
    }

    pub const fn tenths_of_percent(tenths: u16) -> Self {
        Self { tenths_of_percent: if tenths > 1000 { 1000 } else { tenths } }
    }

    /// Rounded up, so that only a light that is off is at 0 %.
    pub fn as_percent(self) -> u8 {
        self.tenths_of_percent.div_ceil(10) as u8
    }

    pub fn as_tenths_of_percent(self) -> u16 {
        self.tenths_of_percent
    }

    pub fn adjusted_by(self, percent: i32) -> Self {
        Self::tenths_of_percent((i32::from(self.tenths_of_percent) + percent * 10).clamp(0, 1000) as u16)
    }
}

pub trait DimmableLight {
    fn set_brightness(&mut self, brightness: Brightness) -> Result<(), Fault>;
    fn brightness(&self) -> Brightness;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn brightness_stays_between_off_and_full() {
        assert_eq!(Brightness::percent(250), Brightness::FULL);
        assert_eq!(Brightness::percent(95).adjusted_by(10), Brightness::FULL);
        assert_eq!(Brightness::percent(5).adjusted_by(-10), Brightness::OFF);
        assert_eq!(Brightness::percent(40).adjusted_by(-10).as_percent(), 30);
    }

    #[test]
    fn only_a_light_that_is_off_is_at_0_percent() {
        assert_eq!(Brightness::tenths_of_percent(1).as_percent(), 1);
        assert_eq!(Brightness::tenths_of_percent(0), Brightness::OFF);
        assert_eq!(Brightness::OFF.as_percent(), 0);
        assert_eq!(Brightness::tenths_of_percent(2000), Brightness::FULL);
    }
}
