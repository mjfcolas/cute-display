use domain::lighting::{Level, Light};
use hal::light::{Brightness, DimmableLight};

pub struct HalLight<L> {
    light: L,
}

impl<L: DimmableLight> HalLight<L> {
    pub fn new(light: L) -> Self {
        Self { light }
    }
}

impl<L: DimmableLight + Send> Light for HalLight<L> {
    fn shine(&mut self, level: Level) {
        if let Err(fault) = self.light.set_brightness(Brightness::tenths_of_percent(level.as_tenths_of_percent())) {
            log::warn!("light: {fault}");
        }
    }
}

#[cfg(test)]
mod tests {
    use hal_testing::light::FakeLight;

    use super::*;

    #[test]
    fn a_level_is_the_same_percentage_of_brightness() {
        let mut light = HalLight::new(FakeLight::default());
        light.shine(Level::percent(30));
        assert_eq!(light.light.brightness().as_percent(), 30);
        light.shine(Level::tenths_of_percent(3));
        assert_eq!(light.light.brightness(), Brightness::tenths_of_percent(3));
        light.shine(Level::OFF);
        assert_eq!(light.light.brightness(), Brightness::OFF);
    }
}
