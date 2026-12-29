use embassy_stm32::adc::{AdcChannel, Exten, RingBufferedAdc, SampleTime};
use embassy_stm32::peripherals::{ADC1, DMA2_CH0, PC3};
use embassy_stm32::triggers::TIM3_TRGO;
use embassy_stm32::Peri;

use crate::init::adc_init::AdcIrqs;

#[embassy_executor::task]
pub async fn adc_task(
    mut adc: embassy_stm32::adc::Adc<'static, ADC1>,
    dma: Peri<'static, DMA2_CH0>,
    thermistor_pin: Peri<'static, PC3>,
) {
    let mut vrefint = adc.enable_vrefint().degrade_adc();
    let mut thermistor = thermistor_pin.degrade_adc();

    let mut dma_buf = [0u16; 4];

    let mut ring: RingBufferedAdc<ADC1> = adc.into_ring_buffered(
        dma,
        &mut dma_buf,
        AdcIrqs,
        [
            (thermistor, SampleTime::CYCLES84),
            (vrefint, SampleTime::CYCLES84),
        ]
        .into_iter(),
        TIM3_TRGO,
        Exten::RISING_EDGE,
    );

    let mut measurements = [0u16; 2];

    loop {
        match ring.read(&mut measurements).await {
            Ok(_) => defmt::info!("adc: {} {}", measurements[0], measurements[1]),
            Err(_) => {}
        }
    }
}