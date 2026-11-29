use esp_hal::{
    Blocking,
    analog::adc::{Adc, AdcCalBasic, AdcConfig, AdcPin, Attenuation},
    peripherals::{ADC1, GPIO1},
};
use libm;
// Lookup table (LUT) to be used for correcting ADC non-linearity issue
// https://github.com/e-tinkers/esp32-adc-calibrate
// https://www.e-tinkers.com/2019/10/using-a-thermistor-with-arduino-and-unexpected-esp32-adc-non-linearity/

const ADC_MAX: f64 = 4095.0;
const REF_RES: f64 = 10_000.0; // Reference resistance in ohms (10kΩ)
const REF_TEMP: f64 = 25.0; // Reference temperature 25°C
const REF_TEMP_K: f64 = celsius_to_kelvin(REF_TEMP); // T0
const R1_RES: f64 = REF_RES; // 10_000.0 ohms
const B_VALUE: f64 = 3950.0;
const V_IN: f64 = 3.3; // Input voltage in volts

const fn kelvin_to_celsius(kelvin: f64) -> f64 {
    kelvin - 273.15
}

const fn celsius_to_kelvin(celsius: f64) -> f64 {
    celsius + 273.15
}

// B Equation to convert resistance to temperature
fn calculate_temperature(current_res: f64, b_val: f64) -> f64 {
    let ln_value = libm::log(current_res / REF_RES); // Use libm for `no_std`
    let inv_t = (1.0 / REF_TEMP_K) + ((1.0 / b_val) * ln_value);
    1.0 / inv_t
}

fn adc_to_resistance(adc_value: f64) -> f64 {
    let x: f64 = adc_value / (ADC_MAX - adc_value);
    R1_RES * x
}

fn adc_to_temperature(adc_value: f64) -> f64 {
    let resistance = adc_to_resistance(adc_value);
    let temperature_kelvin = calculate_temperature(resistance, B_VALUE);
    kelvin_to_celsius(temperature_kelvin)
}

pub struct Ntc<'d> {
    adc: Adc<'d, ADC1<'d>, Blocking>,
    pin: AdcPin<GPIO1<'d>, ADC1<'d>, AdcCalBasic<ADC1<'d>>>,
}

impl<'d> Ntc<'d> {
    pub fn new(adc: ADC1<'d>, pin: GPIO1<'d>) -> Self {
        let mut config = AdcConfig::new();
        let pin = config.enable_pin_with_cal::<_, AdcCalBasic<ADC1<'d>>>(pin, Attenuation::_11dB);
        let adc = Adc::new(adc, config);

        Self { adc, pin }
    }

    pub fn read_temperature(&mut self) -> f64 {
        let adc_value = self.adc.read_blocking(&mut self.pin);
        esp_println::println!("ADC value: {}", adc_value);
        adc_to_temperature(f64::from(adc_value))
    }
}
