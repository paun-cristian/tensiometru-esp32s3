use esp_hal::{
    delay::Delay,
    gpio::{Level, Output, OutputConfig, OutputPin},
};

pub struct Actuators<'d> {
    air_pump: Output<'d>,
    e_valve: Output<'d>,
    delay: Delay,
}

impl<'d> Actuators<'d> {
    pub fn new(air_pump_pin: impl OutputPin + 'd, e_valve_pin: impl OutputPin + 'd) -> Self {
        let config = OutputConfig::default();
        let air_pump = Output::new(air_pump_pin, Level::Low, config);
        let e_valve = Output::new(e_valve_pin, Level::Low, config);

        Self {
            air_pump,
            e_valve,
            delay: Delay::new(),
        }
    }

    pub fn test_e_valve(&mut self) {
        self.e_valve.set_low();
        esp_println::println!("E-valve deactivated");
        self.delay.delay_millis(500);
        self.e_valve.set_high();
        esp_println::println!("E-valve activated");
    }

	pub fn open_e_valve(&mut self) {
		self.e_valve.set_low();
		esp_println::println!("E-valve open");
	}

	pub fn close_e_valve(&mut self) {
		self.e_valve.set_high();
		esp_println::println!("E-valve closed");
	}
}
