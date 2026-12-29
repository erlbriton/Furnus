use embassy_stm32::adc::{Adc, AdcConfig, Resolution};
use embassy_stm32::dma::InterruptHandler as DmaInterruptHandler;
use embassy_stm32::peripherals::{ADC1, ADC2, DMA2_CH0, PC1};
use embassy_stm32::{bind_interrupts, Peri};

bind_interrupts!(pub struct AdcIrqs {
    DMA2_STREAM0 => DmaInterruptHandler<DMA2_CH0>;
});

pub fn init_adc1(adc1: Peri<'static, ADC1>) -> Adc<'static, ADC1> {
    let mut config = AdcConfig::default();
    config.resolution = Some(Resolution::BITS12);

    Adc::new_with_config(adc1, config)
}

pub fn init_adc2(
    adc2: Peri<'static, ADC2>,
    pin: Peri<'static, PC1>,
) -> (Adc<'static, ADC2>, Peri<'static, PC1>) {
    let mut config = AdcConfig::default();
    config.resolution = Some(Resolution::BITS12);

    let adc = Adc::new_with_config(adc2, config);

    (adc, pin)
}