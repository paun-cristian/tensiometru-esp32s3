use crate::error::ErrorType;
use core::fmt::Write as _;
use display_interface::DisplayError;
use embedded_graphics::{
    mono_font::{
        MonoTextStyleBuilder,
        ascii::{FONT_8X13, FONT_8X13_BOLD},
    },
    pixelcolor::BinaryColor,
    prelude::*,
    text::{Baseline, Text},
};
use heapless::String;
use ssd1306::{Ssd1306, mode::BufferedGraphicsMode, prelude::*};

#[derive(Clone, Copy)]
pub enum ScreenState {
    Startup,
    Error(ErrorType),
    Measurement,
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

    pub fn state(&self) -> ScreenState {
        self.state
    }
}

impl<DI> OLedDisplay<DI>
where
    DI: WriteOnlyDataCommand,
{
    pub fn initialize(&mut self) -> Result<(), DisplayError> {
        self.display.init()
    }

    pub fn render(&mut self, temperature: Option<f64>) -> Result<(), DisplayError> {
        match self.state {
            ScreenState::Startup => self.render_startup(),
            ScreenState::Error(error_type) => self.render_error(error_type),
            ScreenState::Measurement => self.render_measurement(temperature),
        }
    }

    fn render_startup(&mut self) -> Result<(), DisplayError> {
        self.display.clear_buffer();
        let text_style = MonoTextStyleBuilder::new()
            .font(&FONT_8X13_BOLD)
            .text_color(BinaryColor::On)
            .build();
        Text::with_baseline(
            "Starting up...",
            Point::new(0, 0),
            text_style,
            Baseline::Top,
        )
        .draw(&mut self.display)?;
        self.display.flush()
    }

    fn render_error(&mut self, error_type: ErrorType) -> Result<(), DisplayError> {
        self.display.clear_buffer();
        let text_style = MonoTextStyleBuilder::new()
            .font(&FONT_8X13_BOLD)
            .text_color(BinaryColor::On)
            .build();
        Text::with_baseline(
            error_type.get_error_message(),
            Point::new(0, 0),
            text_style,
            Baseline::Top,
        )
        .draw(&mut self.display)?;
        self.display.flush()
    }

    fn render_measurement(&mut self, temperature: Option<f64>) -> Result<(), DisplayError> {
        self.display.clear_buffer();
        let text_style = MonoTextStyleBuilder::new()
            .font(&FONT_8X13)
            .text_color(BinaryColor::On)
            .build();
        Text::with_baseline(
            "Measurement mode",
            Point::new(0, 0),
            text_style,
            Baseline::Top,
        )
        .draw(&mut self.display)?;

        let mut temperature_text = String::<16>::new();
        let temperature_label = match temperature {
            Some(value) => {
                if write!(&mut temperature_text, "Temp: {:.1} C", value).is_ok() {
                    temperature_text.as_str()
                } else {
                    "Format error"
                }
            }
            None => "Unavailable",
        };
        Text::with_baseline(
            temperature_label,
            Point::new(0, 20),
            text_style,
            Baseline::Top,
        )
        .draw(&mut self.display)?;

        self.display.flush()
    }
}
