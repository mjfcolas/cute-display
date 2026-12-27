use std::sync::atomic::{AtomicU16, Ordering};
use std::sync::Arc;

use hal::light::{Brightness, DimmableLight};
use hal::Fault;

#[derive(Clone, Default)]
pub struct SimulatedLight {
    tenths_of_percent: Arc<AtomicU16>,
}

impl DimmableLight for SimulatedLight {
    fn set_brightness(&mut self, brightness: Brightness) -> Result<(), Fault> {
        self.tenths_of_percent.store(brightness.as_tenths_of_percent(), Ordering::Relaxed);
        Ok(())
    }

    fn brightness(&self) -> Brightness {
        Brightness::tenths_of_percent(self.tenths_of_percent.load(Ordering::Relaxed))
    }
}

#[cfg(test)]
mod tests {
    use hal_testing::light;

    use super::*;

    #[test]
    fn a_simulated_light_keeps_the_contract() {
        light::check_contract(&mut SimulatedLight::default());
    }
}
