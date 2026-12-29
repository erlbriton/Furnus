// src/init/spi_init.rs

use embassy_stm32::gpio::{Level, Output, Speed};
use embassy_stm32::mode::Blocking;
use embassy_stm32::peripherals::{PC6, PC9, PB5, PC10, SPI3};
use embassy_stm32::spi::{BitOrder, Config, Spi, MODE_0};
use embassy_stm32::time::Hertz;
use embassy_stm32::Peri;

pub struct Hc595<'d> {
    pub spi: Spi<'d, Blocking, embassy_stm32::spi::mode::Master>,
    pub latch: Output<'static>,
    pub mr: Output<'static>,
}

impl<'d> Hc595<'d> {
    // Методы определены ОДИН РАЗ здесь
    pub fn write_byte(&mut self, data: u8) {
        self.spi.blocking_write(&[data]).unwrap();
        self.latch.set_high();
        self.latch.set_low();
    }

    pub fn write_word(&mut self, data: u16) {
        let bytes = data.to_be_bytes();
        self.spi.blocking_write(&bytes).unwrap();
        self.latch.set_high();
        self.latch.set_low();
    }

    pub fn reset(&mut self) {
        self.mr.set_low();
        self.mr.set_high();
    }

    pub fn hc595_reset(&mut self) {
        self.latch.set_high();
        cortex_m::asm::nop();
        cortex_m::asm::nop();
        self.latch.set_low();
        self.mr.set_high();
    }
}

pub fn init_hc595(spi3: Peri<'static, SPI3>, sck: Peri<'static, PC10>, mosi: Peri<'static, PB5>, latch_pin: Peri<'static, PC6>, mr_pin: Peri<'static, PC9>,) -> Hc595<'static> {
    let mut config = Config::default();
    config.mode = MODE_0;
    config.bit_order = BitOrder::MsbFirst;
    config.frequency = Hertz(21_000_000);

    let spi = Spi::new_blocking_txonly(spi3, sck, mosi, config);
    let latch = Output::new(latch_pin, Level::Low, Speed::VeryHigh);
    let mr = Output::new(mr_pin, Level::High, Speed::VeryHigh);

    Hc595 { spi, latch, mr }
}
