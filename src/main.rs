#![no_std]
#![no_main]

mod control;
mod init;

use control::{AdcAvgFilter, adc_task, mode_from_adc, read_adc2_avg3};
use defmt_rtt as _;
use embassy_executor::Spawner;
use embassy_stm32::gpio::{Level, Output, Speed};
use embassy_time::{Duration, Instant, Timer};
use embedded_io_async::Write;
use init::adc_init::{init_adc1, init_adc2};
use init::hc595_task::{HC595_CHANNEL, Hc595Command, hc595_task};
use init::init_dir_3;
use init::spi_init::init_hc595;
use init::timers_init::{init_tim1, init_tim2, init_tim3};
use init::uart_init::{Uart2Irqs, Uart3Irqs, init_uart1, init_uart2_ds18b20, init_uart3_tx_async};
use panic_probe as _;

#[embassy_executor::main]
async fn main(spawner: Spawner) {
    let p = init::system_init::init_mcu();

    let _led = Output::new(p.PB7, Level::High, Speed::Low);

    // 1. USART1: двунаправленный, блокирующий (резерв)
    let mut uart1 = init_uart1(p.USART1, p.PA9, p.PA10);

    // 2. USART2: DS18B20, асинхронный полудуплекс
    let uart2 = init_uart2_ds18b20(p.USART2, p.PA2, p.DMA1_CH6, p.DMA1_CH5, Uart2Irqs);

    // 3. USART3: дисплей, асинхронный TX
    let mut uart3 = init_uart3_tx_async(p.USART3, p.PB10, p.DMA1_CH3, Uart3Irqs);

    uart1.blocking_write(b"uart1 ready\r\n").unwrap();
    uart3.write(b"uart3 ready\r\n").await.unwrap();

    // Проверка смены скорости на ходу для DS18B20
    uart2.set_baudrate(9600).unwrap();
    uart2.set_baudrate(115200).unwrap();

    // 3. SPI2 / Fram память.

    // 4. SPI3 / HC595: передаём владение задаче и сбрасываем перед loop
    let hc595 = init_hc595(p.SPI3, p.PC10, p.PB5, p.PC6, p.PC9);
    spawner.spawn(hc595_task(hc595).unwrap());

    // Вариант с гарантированной постановкой в очередь до loop:
    HC595_CHANNEL.send(Hc595Command::Hc595Reset).await;
    // Либо из не-async кода можно вызвать: reset_hc595_full();

    let mut dir_3 = init_dir_3(p.PC4);
    dir_3.set_high();

    HC595_CHANNEL
        .send(Hc595Command::WriteByte(0b1010_1010))
        .await;
    defmt::info!("SPI3: данные успешно отправлены в сдвиговый регистр");

    // 5. Таймеры
    let _pwm = init_tim1(p.TIM1, p.PA8);
    let _qei = init_tim2(p.TIM2, p.PA15, p.PB3);
    let _tim3 = init_tim3(p.TIM3);

    // 6. АЦП
    let adc = init_adc1(p.ADC1);
    let (mut adc2, mut pin_pc1) = init_adc2(p.ADC2, p.PC1);

    // 7. Фоновая задача ADC1
    spawner.spawn(adc_task(adc, p.DMA2_CH0, p.PC3).unwrap());
    let mut adc_filter = AdcAvgFilter::new(); // Антидребезг

    // 8. Основной цикл
    loop {
        Timer::after(Duration::from_secs(1)).await;

        uart3
            .write(&[
                0x97, 0x10, 0xD6, 0x04, 0xC0, 0x0A, 0x01, 0x01, 0x00, 0x00, 0x01, 0x01, 0x01, 0x00,
                0x97,
            ])
            .await
            .unwrap();

        let raw_avg = read_adc2_avg3(&mut adc2, &mut pin_pc1); // Сырые значения
        let avg = adc_filter.update(raw_avg, Instant::now(), 15, Duration::from_millis(150)); // Усредненные значения
        let mode = mode_from_adc(avg);
        defmt::info!("adc2 raw_avg: {}, avg: {}, mode: {}", raw_avg, avg, mode);
        defmt::info!("adc2 raw_avg: {}, avg: {}", raw_avg, avg);
    }
}
