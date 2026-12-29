use embassy_stm32::dma::InterruptHandler as DmaInterruptHandler;
use embassy_stm32::mode::{Async, Blocking};
use embassy_stm32::peripherals::{
    DMA1_CH3, DMA1_CH5, DMA1_CH6, PA10, PA2, PA9, PB10, USART1, USART2, USART3,
};
use embassy_stm32::usart::{
    Config, HalfDuplexReadback, InterruptHandler, OutputConfig, Uart, UartTx,
};
use embassy_stm32::{bind_interrupts, Peri};

bind_interrupts!(pub struct Uart3Irqs {
    USART3 => InterruptHandler<USART3>;
    DMA1_STREAM3 => DmaInterruptHandler<DMA1_CH3>;
});

bind_interrupts!(pub struct Uart2Irqs {
    USART2 => InterruptHandler<USART2>;
    DMA1_STREAM5 => DmaInterruptHandler<DMA1_CH5>;
    DMA1_STREAM6 => DmaInterruptHandler<DMA1_CH6>;
});

// USART1: двунаправленный, блокирующий (резерв под заливку прошивки)
pub fn init_uart1(
    usart1: Peri<'static, USART1>,
    tx: Peri<'static, PA9>,
    rx: Peri<'static, PA10>,
) -> Uart<'static, Blocking> {
    let mut config = Config::default();
    config.baudrate = 115200;

    Uart::new_blocking(usart1, rx, tx, config).unwrap()
}

// USART2: асинхронный полудуплекс для DS18B20
pub fn init_uart2_ds18b20(
    usart2: Peri<'static, USART2>,
    pin: Peri<'static, PA2>,
    tx_dma: Peri<'static, DMA1_CH6>,
    rx_dma: Peri<'static, DMA1_CH5>,
    irqs: Uart2Irqs,
) -> Uart<'static, Async> {
    let mut config = Config::default();
    config.baudrate = 115200;

    // 1-Wire: open-drain, подтяжка только внешняя
    config.tx_config = OutputConfig::OpenDrain;

    Uart::new_half_duplex(
        usart2,
        pin,
        tx_dma,
        rx_dma,
        irqs,
        config,
        HalfDuplexReadback::Readback,
    )
    .unwrap()
}

// USART2: старая блокирующая версия — удалить после проверки асинхронной
pub fn init_uart2_half_duplex(
    usart2: Peri<'static, USART2>,
    pin: Peri<'static, PA2>,
) -> Uart<'static, Blocking> {
    let mut config = Config::default();
    config.baudrate = 115200;

    Uart::new_blocking_half_duplex(usart2, pin, config, HalfDuplexReadback::NoReadback).unwrap()
}

// USART3: асинхронный, только TX (дисплей)
pub fn init_uart3_tx_async(
    usart3: Peri<'static, USART3>,
    tx: Peri<'static, PB10>,
    tx_dma: Peri<'static, DMA1_CH3>,
    irqs: Uart3Irqs,
) -> UartTx<'static, Async> {
    let mut config = Config::default();
    config.baudrate = 115200;

    UartTx::new(usart3, tx, tx_dma, irqs, config).unwrap()
}