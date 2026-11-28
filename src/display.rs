use crate::error::ErrorType;
use display_interface::DisplayError;
use embedded_graphics::{
    mono_font::{
        MonoFont, MonoTextStyleBuilder,
        ascii::{FONT_8X13, FONT_8X13_BOLD, FONT_8X13_ITALIC},
    },
    pixelcolor::BinaryColor,
    prelude::*,
    text::{Baseline, Text},
};
use ssd1306::{Ssd1306, mode::BufferedGraphicsMode, prelude::*};

#[derive(Clone, Copy)]
pub enum ScreenState {
    Startup,
    Error(ErrorType),
    Measurement,
}

impl ScreenState {
    pub fn get_text(&self) -> (&'static str, &'static MonoFont<'static>) {
        match self {
            Self::Startup => ("Ready to measure", &FONT_8X13),
            Self::Error(error) => (error.get_error_message(), &FONT_8X13_BOLD),
            Self::Measurement => ("Measurement in progress", &FONT_8X13_ITALIC),
        }
    }
}

pub struct OLedDisplay<DI> {
    state: ScreenState,
    display: Ssd1306<DI, DisplaySize128x64, BufferedGraphicsMode<DisplaySize128x64>>,
}

impl<DI> OLedDisplay<DI> {
    pub fn new(interface: DI) -> Self {
        let display = Ssd1306::new(interface, DisplaySize128x64, DisplayRotation::Rotate0)
            .into_buffered_graphics_mode();

        Self {
            state: ScreenState::Startup,
            display,
        }
    }

    pub fn set_state(&mut self, state: ScreenState) {
        self.state = state;
    }
}

impl<DI> OLedDisplay<DI>
where
    DI: WriteOnlyDataCommand,
{
    pub fn initialize(&mut self) -> Result<(), DisplayError> {
        self.display.init()
    }

    pub fn render(&mut self) -> Result<(), DisplayError> {
        let (text, font) = self.state.get_text();
        let text_style = MonoTextStyleBuilder::new()
            .font(font)
            .text_color(BinaryColor::On)
            .build();

        self.display.clear(BinaryColor::Off)?;
        Text::with_baseline(text, Point::zero(), text_style, Baseline::Top)
            .draw(&mut self.display)?;
        self.display.flush()
    }
}
