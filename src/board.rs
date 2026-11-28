use crate::display::OLedDisplay;
use esp_hal::{
    Blocking,
    clock::CpuClock,
    i2c::master::{Config as I2cConfig, I2c},
    peripherals::Peripherals,
    time::{Duration, Instant},
};
use ssd1306::{I2CDisplayInterface, prelude::I2CInterface};

type BoardDisplayInterface = I2CInterface<I2c<'static, Blocking>>;

pub struct Board {
    display: OLedDisplay<BoardDisplayInterface>,
}

impl Board {
    pub fn run() -> ! {
        let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
        let peripherals = esp_hal::init(config);
        let mut board = Self::new(peripherals);

        if let Err(error) = board.display.initialize() {
            esp_println::println!("OLED initialization failed: {:?}", error);
            loop {}
        }

        if let Err(error) = board.display.render() {
            esp_println::println!("OLED rendering failed: {:?}", error);
            loop {}
        }

        loop {
            let delay_start = Instant::now();

			board.display.render().unwrap();

            while delay_start.elapsed() < Duration::from_millis(500) {}
        }
    }

    fn new(peripherals: Peripherals) -> Self {
        let i2c = match I2c::new(peripherals.I2C0, I2cConfig::default()) {
            Ok(i2c) => i2c.with_sda(peripherals.GPIO9).with_scl(peripherals.GPIO8),
            Err(error) => {
                esp_println::println!("I2C configuration failed: {:?}", error);
                loop {}
            }
        };

        let display = OLedDisplay::new(I2CDisplayInterface::new(i2c));

        let _gpio27 = peripherals.GPIO27;
        let _gpio28 = peripherals.GPIO28;
        let _gpio29 = peripherals.GPIO29;
        let _gpio30 = peripherals.GPIO30;
        let _gpio31 = peripherals.GPIO31;
        let _gpio32 = peripherals.GPIO32;

        Self { display }
    }
}
