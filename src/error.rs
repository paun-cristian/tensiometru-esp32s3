#[derive(Clone, Copy)]
pub enum ErrorType {
    NoError,
    I2cError,
    NtcError,
    AdcError,
    DisplayError,
    OtherError,
}

impl ErrorType {
    pub fn get_error_message(&self) -> &'static str {
        match self {
            ErrorType::NoError => "No error",
            ErrorType::I2cError => "I2C error",
            ErrorType::NtcError => "NTC error",
            ErrorType::AdcError => "ADC error",
            ErrorType::DisplayError => "Display error",
            ErrorType::OtherError => "Other error",
        }
    }
}
