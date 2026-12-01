use crate::{
    actuators::Actuators,
    display::{OLedDisplay, ScreenState},
    error::ErrorType,
    ntc_driver::Ntc,
};
use esp_hal::{
    Blocking,
    analog::adc::{Adc, AdcCalBasic, AdcConfig, Attenuation},
    clock::CpuClock,
    i2c::master::{Config as I2cConfig, I2c},
    peripherals::{ADC1, Peripherals},
    time::{Duration, Instant},
};
use ssd1306::{I2CDisplayInterface, prelude::I2CInterface};

type BoardDisplayInterface = I2CInterface<I2c<'static, Blocking>>;

pub struct Board {
    display: OLedDisplay<BoardDisplayInterface>,
    adc: Adc<'static, ADC1<'static>, Blocking>,
    ntc: Ntc<'static>,
    actuators: Actuators<'static>,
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

		board.actuators.close_e_valve();
        board.display.set_state(ScreenState::Measurement);
        loop {
            let delay_start = Instant::now();
			

            if let Err(error) = board.render() {
                esp_println::println!("OLED rendering failed: {:?}", error);
                board
                    .display
                    .set_state(ScreenState::Error(ErrorType::DisplayError));
            }

            while delay_start.elapsed() < Duration::from_millis(500) {}
        }
    }

    fn new(peripherals: Peripherals) -> Self {
        let mut adc_config = AdcConfig::new();
        let ntc_pin = adc_config.enable_pin_with_cal::<_, AdcCalBasic<ADC1<'static>>>(
            peripherals.GPIO1,
            Attenuation::_11dB,
        );
        let adc = Adc::new(peripherals.ADC1, adc_config);
        let ntc = Ntc::new(ntc_pin);
        let actuators = Actuators::new(peripherals.GPIO4, peripherals.GPIO5);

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

        Self {
            display,
            adc,
            ntc,
            actuators,
        }
    }

    fn render(&mut self) -> Result<(), display_interface::DisplayError> {
        let temperature = match self.display.state() {
            ScreenState::Measurement => Some(self.ntc.read_temperature(&mut self.adc)),
            ScreenState::Startup | ScreenState::Error(_) => None,
        };

        self.display.render(temperature)
    }
}
