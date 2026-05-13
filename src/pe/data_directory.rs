#[derive(Debug, Clone, Copy, Default)]
#[repr(C)]
pub struct ImageDataDirectory {
    pub virtual_address: u32,
    pub size: u32,
}

impl ImageDataDirectory {
    pub fn new(virtual_address: u32, size: u32) -> Self {
        Self { virtual_address, size }
    }
    
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(8);
        bytes.extend_from_slice(&self.virtual_address.to_le_bytes());
        bytes.extend_from_slice(&self.size.to_le_bytes());
        bytes
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct DataDirectoryBuilder([ImageDataDirectory; 16]);

impl DataDirectoryBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set(mut self, index: usize, rva: u32, size: u32) -> Self {
        self.0[index] = ImageDataDirectory::new(rva, size);
        self
    }

    pub fn export(mut self, rva: u32, size: u32) -> Self {
        self.0[0] = ImageDataDirectory::new(rva, size);
        self
    }

    pub fn import(mut self, rva: u32, size: u32) -> Self {
        self.0[1] = ImageDataDirectory::new(rva, size);
        self
    }

    pub fn resource(mut self, rva: u32, size: u32) -> Self {
        self.0[2] = ImageDataDirectory::new(rva, size);
        self
    }

    pub fn exception(mut self, rva: u32, size: u32) -> Self {
        self.0[3] = ImageDataDirectory::new(rva, size);
        self
    }

    pub fn security(mut self, rva: u32, size: u32) -> Self {
        self.0[4] = ImageDataDirectory::new(rva, size);
        self
    }

    pub fn base_reloc(mut self, rva: u32, size: u32) -> Self {
        self.0[5] = ImageDataDirectory::new(rva, size);
        self
    }

    pub fn debug(mut self, rva: u32, size: u32) -> Self {
        self.0[6] = ImageDataDirectory::new(rva, size);
        self
    }

    pub fn architecture(mut self, rva: u32, size: u32) -> Self {
        self.0[7] = ImageDataDirectory::new(rva, size);
        self
    }

    pub fn global_ptr(mut self, rva: u32, size: u32) -> Self {
        self.0[8] = ImageDataDirectory::new(rva, size);
        self
    }

    pub fn tls(mut self, rva: u32, size: u32) -> Self {
        self.0[9] = ImageDataDirectory::new(rva, size);
        self
    }

    pub fn load_config(mut self, rva: u32, size: u32) -> Self {
        self.0[10] = ImageDataDirectory::new(rva, size);
        self
    }

    pub fn bound_import(mut self, rva: u32, size: u32) -> Self {
        self.0[11] = ImageDataDirectory::new(rva, size);
        self
    }

    pub fn iat(mut self, rva: u32, size: u32) -> Self {
        self.0[12] = ImageDataDirectory::new(rva, size);
        self
    }

    pub fn delay_import(mut self, rva: u32, size: u32) -> Self {
        self.0[13] = ImageDataDirectory::new(rva, size);
        self
    }

    pub fn clr(mut self, rva: u32, size: u32) -> Self {
        self.0[14] = ImageDataDirectory::new(rva, size);
        self
    }

    pub fn reserved(mut self, rva: u32, size: u32) -> Self {
        self.0[15] = ImageDataDirectory::new(rva, size);
        self
    }

    pub fn build(self) -> [ImageDataDirectory; 16] {
        self.0
    }
}