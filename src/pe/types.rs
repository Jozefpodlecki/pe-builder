use std::fmt::{Debug, Display};

pub trait ToBytes {
    fn to_le_bytes(&self) -> Box<[u8]>;
}

impl ToBytes for u32 {
    fn to_le_bytes(&self) -> Box<[u8]> {
        u32::to_le_bytes(*self).into()
    }
}

impl ToBytes for u64 {
    fn to_le_bytes(&self) -> Box<[u8]> {
        u64::to_le_bytes(*self).into()
    }
}

pub trait PeType: Debug {
    const MAGIC: u16;
    const OPTIONAL_HEADER_SIZE: u16;
    const FILE_CHARACTERISTICS: u16;
    const MACHINE: u16;
    const ENTRYPOINT_OPTIONAL: bool;
    type Size: ToBytes + Display + Debug + Default + Clone + Copy;
    
    fn default_image_base() -> Self::Size;
}

#[derive(Debug, Default, Clone)]
pub struct X86Exe;

#[derive(Debug, Default, Clone)]
pub struct X86Dll;

#[derive(Debug, Default, Clone)]
pub struct X64Exe;

#[derive(Debug, Default, Clone)]
pub struct X64Dll;

impl PeType for X86Exe {
    const MAGIC: u16 = 0x010B;
    const OPTIONAL_HEADER_SIZE: u16 = 224;
    const FILE_CHARACTERISTICS: u16 = 0x0000;
    const MACHINE: u16 = 0x014C;
    const ENTRYPOINT_OPTIONAL: bool = false;
    type Size = u32;
    
    fn default_image_base() -> Self::Size {
        0x00400000
    }
}

impl PeType for X86Dll {
    const MAGIC: u16 = 0x010B;
    const OPTIONAL_HEADER_SIZE: u16 = 224;
    const FILE_CHARACTERISTICS: u16 = 0x2000;
    const MACHINE: u16 = 0x014C;
    const ENTRYPOINT_OPTIONAL: bool = true;
    type Size = u32;
    
    fn default_image_base() -> Self::Size {
        0x10000000
    }
}

impl PeType for X64Exe {
    const MAGIC: u16 = 0x020B;
    const OPTIONAL_HEADER_SIZE: u16 = 240;
    const FILE_CHARACTERISTICS: u16 = 0x0000;
    const MACHINE: u16 = 0x8664;
    const ENTRYPOINT_OPTIONAL: bool = true;
    type Size = u64;
    
    fn default_image_base() -> Self::Size {
        0x140000000
    }
}

impl PeType for X64Dll {
    const MAGIC: u16 = 0x020B;
    const OPTIONAL_HEADER_SIZE: u16 = 240;
    const FILE_CHARACTERISTICS: u16 = 0x2000;
    const MACHINE: u16 = 0x8664;
    const ENTRYPOINT_OPTIONAL: bool = true;
    type Size = u64;
    
    fn default_image_base() -> Self::Size {
        0x180000000
    }
}

#[derive(Copy, Clone, Debug, Default)]
#[repr(C)]
pub struct ImageVersion<T> {
    pub major: T,
    pub minor: T,
}