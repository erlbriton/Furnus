use embassy_stm32::gpio::Output;
use embassy_stm32::mode::Blocking;
use embassy_stm32::spi::{Error as SpiError, Spi};

const CMD_WREN: u8 = 0x06;
const CMD_WRDI: u8 = 0x04;
const CMD_RDSR: u8 = 0x05;
const CMD_WRSR: u8 = 0x01;
const CMD_READ: u8 = 0x03;
const CMD_WRITE: u8 = 0x02;
const STATUS_WEL: u8 = 1 << 1;

pub const FRAM_SIZE: usize = 256;

// Смещения параметров, сохранённые из вашего прежнего Fram.hpp
pub const TARGET_TEMP: u8 = 0;
pub const TARGET_MODE: u8 = 1;
pub const CURRENT_MINUTS: u8 = 2;
pub const CURRENT_HOURS: u8 = 3;
pub const DIRECTION_TIME: u8 = 4;
pub const OPERATING_MODE: u8 = 5;
pub const H_BYTE_MINUTS_COUNTER: u8 = 6;
pub const L_BYTE_MINUTS_COUNTER: u8 = 7;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FramError {
    Spi(SpiError),
    OutOfBounds,
}

impl From<SpiError> for FramError {
    fn from(err: SpiError) -> Self {
        Self::Spi(err)
    }
}

pub struct Fram<'d> {
    spi: Spi<'d, Blocking>,
    cs: Output<'d>,
}

impl<'d> Fram<'d> {
    pub fn new(spi: Spi<'d, Blocking>, mut cs: Output<'d>) -> Self {
        cs.set_high();
        Self { spi, cs }
    }

    fn check_range(addr: u8, len: usize) -> Result<(), FramError> {
        if len == 0 {
            return Ok(());
        }
        if (addr as usize) + len > FRAM_SIZE {
            return Err(FramError::OutOfBounds);
        }
        Ok(())
    }

    pub fn write_enable(&mut self) -> Result<(), FramError> {
        self.cs.set_low();
        let res = self.spi.blocking_write(&[CMD_WREN]);
        self.cs.set_high();
        res.map_err(FramError::from)
    }

    pub fn write_disable(&mut self) -> Result<(), FramError> {
        self.cs.set_low();
        let res = self.spi.blocking_write(&[CMD_WRDI]);
        self.cs.set_high();
        res.map_err(FramError::from)
    }

    pub fn read_status(&mut self) -> Result<u8, FramError> {
        let mut buf = [CMD_RDSR, 0x00];
        self.cs.set_low();
        let res = self.spi.blocking_transfer_in_place(&mut buf);
        self.cs.set_high();
        res.map(|_| buf[1]).map_err(FramError::from)
    }

    pub fn write_status(&mut self, value: u8) -> Result<(), FramError> {
        self.write_enable()?;
        self.cs.set_low();
        let res = self.spi.blocking_write(&[CMD_WRSR, value]);
        self.cs.set_high();
        res.map_err(FramError::from)
    }

    pub fn read(&mut self, addr: u8, buf: &mut [u8]) -> Result<(), FramError> {
        Self::check_range(addr, buf.len())?;
        if buf.is_empty() {
            return Ok(());
        }

        self.cs.set_low();
        let res = (|| -> Result<(), SpiError> {
            self.spi.blocking_write(&[CMD_READ, addr])?;
            self.spi.blocking_read(buf)?;
            Ok(())
        })();
        self.cs.set_high();
        res.map_err(FramError::from)
    }

    pub fn write(&mut self, addr: u8, data: &[u8]) -> Result<(), FramError> {
        Self::check_range(addr, data.len())?;
        if data.is_empty() {
            return Ok(());
        }

        self.write_enable()?;

        self.cs.set_low();
        let res = (|| -> Result<(), SpiError> {
            self.spi.blocking_write(&[CMD_WRITE, addr])?;
            self.spi.blocking_write(data)?;
            Ok(())
        })();
        self.cs.set_high();

        if res.is_err() {
            let _ = self.write_disable();
        }
        res.map_err(FramError::from)
    }

    pub fn read_u8(&mut self, addr: u8) -> Result<u8, FramError> {
        let mut buf = [0u8; 1];
        self.read(addr, &mut buf)?;
        Ok(buf[0])
    }

    pub fn write_u8(&mut self, addr: u8, value: u8) -> Result<(), FramError> {
        self.write(addr, &[value])
    }

    pub fn read_params(&mut self) -> Result<[u8; 8], FramError> {
        let mut buf = [0u8; 8];
        self.read(0, &mut buf)?;
        Ok(buf)
    }

    pub fn write_params(&mut self, params: &[u8; 8]) -> Result<(), FramError> {
        self.write(0, params)
    }

    pub fn check_wel_after_wren(&mut self) -> Result<bool, FramError> {
        self.write_enable()?;
        let status = self.read_status()?;
        Ok((status & STATUS_WEL) != 0)
    }
}
