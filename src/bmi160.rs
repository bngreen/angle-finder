use crate::vec3::Vec3;

#[repr(u8)]
#[allow(dead_code)]
enum Registers {
    ChipId = 0,
    Error = 2,
    PMUStatus = 3,
    Data = 0x0c,
    Status = 0x1b,
    AccConfig = 0x40,
    AccRange = 0x41,
    GyrConfig = 0x42,
    GyrRange = 0x43,
    FocConf = 0x69,
    Offset = 0x71,
    Cmd = 0x7e,
}

pub trait I2CDev {
    async fn write_read(&mut self, addr: u8, write: &[u8], read: &mut [u8]);
    async fn write(&mut self, addr: u8, write: &[u8]);
}

impl<'d, MI: embassy_stm32::i2c::mode::MasterMode> I2CDev
    for embassy_stm32::i2c::I2c<'d, embassy_stm32::mode::Async, MI>
{
    async fn write_read(&mut self, addr: u8, write: &[u8], read: &mut [u8]) {
        embassy_stm32::i2c::I2c::write_read(self, addr, write, read)
            .await
            .unwrap();
    }

    async fn write(&mut self, addr: u8, write: &[u8]) {
        embassy_stm32::i2c::I2c::write(self, addr, write)
            .await
            .unwrap();
    }
}

const ADDR: u8 = 0x69;

const ACC_MUL: f32 = 1. / 16384.; // 2g
const GYR_MUL: f32 = 1. / 131.2; // 250 dps

pub struct BMI160<I: I2CDev> {
    i2c: I,
}

impl<I: I2CDev> BMI160<I> {
    pub fn new(i2c: I) -> Self {
        Self { i2c }
    }
    pub async fn init(&mut self) {
        self.i2c
            .write(ADDR, &[Registers::AccConfig as u8, 0b0010_1100])
            .await;
        self.i2c
            .write(ADDR, &[Registers::AccRange as u8, 0b0000_0011])
            .await;
        self.i2c
            .write(ADDR, &[Registers::GyrConfig as u8, 0b0010_1100])
            .await;
        self.i2c
            .write(ADDR, &[Registers::GyrRange as u8, 0b0000_0011])
            .await;
        self.i2c
            .write(ADDR, &[Registers::Cmd as u8, 0b0001_0001])
            .await;
        self.i2c
            .write(ADDR, &[Registers::Cmd as u8, 0b0001_0101])
            .await;
    }
    pub async fn read(&mut self) -> (Vec3, Vec3) {
        let mut buff = [0; 12];
        self.i2c
            .write_read(ADDR, &[Registers::Data as u8], &mut buff)
            .await;
        let gx = i16::from_le_bytes([buff[0], buff[1]]) as f32 * GYR_MUL;
        let gy = i16::from_le_bytes([buff[2], buff[3]]) as f32 * GYR_MUL;
        let gz = i16::from_le_bytes([buff[4], buff[5]]) as f32 * GYR_MUL;
        let ax = i16::from_le_bytes([buff[6], buff[7]]) as f32 * ACC_MUL;
        let ay = i16::from_le_bytes([buff[8], buff[9]]) as f32 * ACC_MUL;
        let az = i16::from_le_bytes([buff[10], buff[11]]) as f32 * ACC_MUL;
        (Vec3::new(ax, ay, az), Vec3::new(gx, gy, gz))
    }
}
