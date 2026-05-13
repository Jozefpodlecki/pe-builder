pub struct DllCharacteristicsBuilder(u16);

impl DllCharacteristicsBuilder {
    pub fn new() -> Self {
        Self(0)
    }

    pub fn high_entropy_va(mut self) -> Self {
        self.0 |= 0x0020;
        self
    }

    pub fn dynamic_base(mut self) -> Self {
        self.0 |= 0x0040;
        self
    }

    pub fn force_integrity(mut self) -> Self {
        self.0 |= 0x0080;
        self
    }

    pub fn nx_compat(mut self) -> Self {
        self.0 |= 0x0100;
        self
    }

    pub fn no_isolation(mut self) -> Self {
        self.0 |= 0x0200;
        self
    }

    pub fn no_seh(mut self) -> Self {
        self.0 |= 0x0400;
        self
    }

    pub fn no_bind(mut self) -> Self {
        self.0 |= 0x0800;
        self
    }

    pub fn appcontainer(mut self) -> Self {
        self.0 |= 0x1000;
        self
    }

    pub fn wdm_driver(mut self) -> Self {
        self.0 |= 0x2000;
        self
    }

    pub fn guard_cf(mut self) -> Self {
        self.0 |= 0x4000;
        self
    }

    pub fn terminal_server_aware(mut self) -> Self {
        self.0 |= 0x8000;
        self
    }

    pub fn build(self) -> u16 {
        self.0
    }
}

impl Default for DllCharacteristicsBuilder {
    fn default() -> Self {
        Self::new()
    }
}

pub enum Subsystem {
    Native = 1,
    WindowsGui = 2,
    WindowsCui = 3,
    WindowsCeGui = 4,
    EfiApplication = 10,
    EfiBootServiceDriver = 11,
    EfiRuntimeDriver = 12,
    EfiRom = 13,
    Xbox = 14,
    WindowsBootApplication = 16,
}

impl From<Subsystem> for u16 {
    fn from(subsystem: Subsystem) -> Self {
        subsystem as u16
    }
}

impl From<Subsystem> for u32 {
    fn from(subsystem: Subsystem) -> Self {
        subsystem as u32
    }
}

impl TryFrom<u16> for Subsystem {
    type Error = anyhow::Error;
    
    fn try_from(value: u16) -> Result<Self, Self::Error> {
        match value {
            1 => Ok(Self::Native),
            2 => Ok(Self::WindowsGui),
            3 => Ok(Self::WindowsCui),
            4 => Ok(Self::WindowsCeGui),
            10 => Ok(Self::EfiApplication),
            11 => Ok(Self::EfiBootServiceDriver),
            12 => Ok(Self::EfiRuntimeDriver),
            13 => Ok(Self::EfiRom),
            14 => Ok(Self::Xbox),
            16 => Ok(Self::WindowsBootApplication),
            _ => anyhow::bail!("Invalid subsystem value: {}", value),
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FileCharacteristics(u16);

impl FileCharacteristics {
    pub const EXECUTABLE_IMAGE: Self = Self(0x0002);
    pub const LARGE_ADDRESS_AWARE: Self = Self(0x0020);
    pub const DLL: Self = Self(0x2000);
    
    pub fn new() -> Self {
        Self(0)
    }
    
    pub fn set(&mut self, flag: Self) {
        self.0 |= flag.0;
    }
    
    pub fn contains(&self, flag: Self) -> bool {
        self.0 & flag.0 != 0
    }
    
    pub fn as_u16(&self) -> u16 {
        self.0
    }
}

impl From<u16> for FileCharacteristics {
    fn from(value: u16) -> Self {
        Self(value)
    }
}

impl From<FileCharacteristics> for u16 {
    fn from(val: FileCharacteristics) -> Self {
        val.0
    }
}

impl Default for FileCharacteristics {
    fn default() -> Self {
        Self::new()
    }
}


use std::ops::{BitOr, BitOrAssign};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SectionFlags(u32);

impl SectionFlags {
    pub const fn new(flags: u32) -> Self {
        Self(flags)
    }
    
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }
    
    pub const fn contains(self, other: Self) -> bool {
        (self.0 & other.0) == other.0
    }
    
    pub const fn insert(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
    
    pub const fn remove(self, other: Self) -> Self {
        Self(self.0 & !other.0)
    }
    
    pub const fn bits(self) -> u32 {
        self.0
    }
    
    pub fn text() -> Self {
        Self::CODE | Self::MEM_EXECUTE | Self::MEM_READ
    }
    
    pub fn data() -> Self {
        Self::INITIALIZED_DATA | Self::MEM_READ | Self::MEM_WRITE
    }
    
    pub fn rdata() -> Self {
        Self::INITIALIZED_DATA | Self::MEM_READ
    }
    
    pub fn reloc() -> Self {
        Self::INITIALIZED_DATA | Self::MEM_READ | Self::MEM_DISCARDABLE
    }
    
    pub const CODE: Self = Self(0x00000020);
    pub const INITIALIZED_DATA: Self = Self(0x00000040);
    pub const UNINITIALIZED_DATA: Self = Self(0x00000080);
    pub const MEM_EXECUTE: Self = Self(0x20000000);
    pub const MEM_READ: Self = Self(0x40000000);
    pub const MEM_WRITE: Self = Self(0x80000000);
    pub const MEM_DISCARDABLE: Self = Self(0x02000000);
    
    pub const TEXT: Self = Self(
        Self::CODE.0 | 
        Self::MEM_EXECUTE.0 | 
        Self::MEM_READ.0
    );
    
    pub const DATA: Self = Self(
        Self::INITIALIZED_DATA.0 | 
        Self::MEM_READ.0 | 
        Self::MEM_WRITE.0
    );
    
    pub const RDATA: Self = Self(
        Self::INITIALIZED_DATA.0 | 
        Self::MEM_READ.0
    );
    
    pub const RELOC: Self = Self(
        Self::INITIALIZED_DATA.0 | 
        Self::MEM_READ.0 | 
        Self::MEM_DISCARDABLE.0
    );
}

impl BitOr for SectionFlags {
    type Output = Self;
    
    fn bitor(self, rhs: Self) -> Self {
        Self(self.0 | rhs.0)
    }
}

impl BitOrAssign for SectionFlags {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
    }
}

impl From<u32> for SectionFlags {
    fn from(flags: u32) -> Self {
        Self(flags)
    }
}

impl From<SectionFlags> for u32 {
    fn from(flags: SectionFlags) -> Self {
        flags.0
    }
}

impl std::fmt::Binary for SectionFlags {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

pub mod data_directory_index {
    pub const EXPORT: usize = 0;
    pub const IMPORT: usize = 1;
    pub const RESOURCE: usize = 2;
    pub const EXCEPTION: usize = 3;
    pub const SECURITY: usize = 4;
    pub const BASERELOC: usize = 5;
    pub const DEBUG: usize = 6;
    pub const ARCHITECTURE: usize = 7;
    pub const GLOBALPTR: usize = 8;
    pub const TLS: usize = 9;
    pub const LOAD_CONFIG: usize = 10;
    pub const BOUND_IMPORT: usize = 11;
    pub const IAT: usize = 12;
    pub const DELAY_IMPORT: usize = 13;
    pub const CLR: usize = 14;
    pub const RESERVED: usize = 15;
}