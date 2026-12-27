use std::sync::Arc;

use domain::apps::{AppId, AppService, Services};
use domain::settings::Look;
use embedded_graphics::pixelcolor::BinaryColor;
use embedded_graphics::prelude::*;
use embedded_graphics::primitives::Rectangle;

use crate::controls::Input;
use crate::description::Description;

pub trait DrawWithin {
    fn draw_within<D: DrawTarget<Color = BinaryColor>>(&self, target: &mut D, area: Rectangle);

    /// The same in the minimal look. A screen that has no minimal look keeps the full one.
    fn draw_minimal_within<D: DrawTarget<Color = BinaryColor>>(&self, target: &mut D, area: Rectangle) {
        self.draw_within(target, area);
    }
}

pub trait Describe {
    fn describe(&self) -> Description;
}

pub trait Screen {
    type UiState: DrawWithin + Describe;

    fn entered(&mut self) {}
    fn left(&mut self) {}
    /// Changes each time what the screen shows changed without an input: the screen is then
    /// redrawn. Screens that change only on input keep the default.
    fn version(&self) -> u64 {
        0
    }
    fn on_input(&mut self, input: Input);
    fn ui_state(&self) -> Self::UiState;
}

pub trait HostedScreen<D: DrawTarget<Color = BinaryColor>> {
    fn entered(&mut self);
    fn left(&mut self);
    fn version(&self) -> u64;
    fn on_input(&mut self, input: Input);
    fn draw(&self, target: &mut D, area: Rectangle, look: Look) -> Description;
}

impl<D: DrawTarget<Color = BinaryColor>, S: Screen> HostedScreen<D> for S {
    fn entered(&mut self) {
        Screen::entered(self);
    }

    fn left(&mut self) {
        Screen::left(self);
    }

    fn version(&self) -> u64 {
        Screen::version(self)
    }

    fn on_input(&mut self, input: Input) {
        Screen::on_input(self, input);
    }

    fn draw(&self, target: &mut D, area: Rectangle, look: Look) -> Description {
        let state = self.ui_state();
        match look {
            Look::Full => state.draw_within(target, area),
            Look::Minimal => state.draw_minimal_within(target, area),
        }
        state.describe()
    }
}

pub struct InstalledApp<D> {
    pub service: Arc<dyn AppService>,
    pub screen: Box<dyn HostedScreen<D> + Send>,
}

pub type Install<D> = fn(&dyn Services) -> InstalledApp<D>;

pub struct Installable<D> {
    pub id: AppId,
    pub title: &'static str,
    pub install: Install<D>,
}
