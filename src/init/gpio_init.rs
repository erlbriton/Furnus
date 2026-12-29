use embassy_stm32::Peri;
use embassy_stm32::gpio::{Input, Level, Output, Pull, Speed, OutputOpenDrain};
use embassy_stm32::peripherals::{PA1, PB0, PB1, PB6, PB8, PB9, PB12, PB13, PC4, PC7, PC8, PC12, PC13, PC14, PC15};

// === ВЫХОДЫ ===


pub fn init_flash_cs(pin: Peri<'static, PB0>) -> Output<'static> {
    Output::new(pin, Level::High, Speed::VeryHigh)
}

pub fn init_3_tens(pin: Peri<'static, PB6>) -> Output<'static> {
    Output::new(pin, Level::High, Speed::Low)
}

pub fn init_flash_data(pin: Peri<'static, PB12>) -> OutputOpenDrain<'static> {
    OutputOpenDrain::new(pin, Level::High, Speed::VeryHigh)
}

pub fn init_flash_clock(pin: Peri<'static, PB13>) -> Output<'static> {
    Output::new(pin, Level::High, Speed::VeryHigh)
}

pub fn init_dir_3(pin: Peri<'static, PC4>) -> OutputOpenDrain<'static> {
    OutputOpenDrain::new(pin, Level::High, Speed::Low)
}

pub fn init_fan_out(pin: Peri<'static, PC7>) -> OutputOpenDrain<'static> {
    OutputOpenDrain::new(pin, Level::Low, Speed::Low)
}

pub fn init_light(pin: Peri<'static, PC8>) -> OutputOpenDrain<'static> {
    OutputOpenDrain::new(pin, Level::Low, Speed::Low)
}

pub fn init_off(pin: Peri<'static, PC12>) -> Output<'static> {
    Output::new(pin, Level::High, Speed::Medium)
}



// === ВХОДЫ ===

pub fn init_oe(pin: Peri<'static, PA1>) -> Input<'static> {
    Input::new(pin, Pull::None)
}

pub fn init_door(pin: Peri<'static, PB1>) -> Input<'static> {
    Input::new(pin, Pull::None)
}

pub fn init_button(pin: Peri<'static, PB8>) -> Input<'static> {
    Input::new(pin, Pull::None)
}

pub fn init_io_right(pin: Peri<'static, PC13>) -> Input<'static> {
   Input::new(pin, Pull::None)
}

pub fn init_io_down(pin: Peri<'static, PC14>) -> Input<'static> {
    Input::new(pin, Pull::None)
}

pub fn init_io_grill(pin: Peri<'static, PC15>) -> Input<'static> {
    Input::new(pin, Pull::None)
}