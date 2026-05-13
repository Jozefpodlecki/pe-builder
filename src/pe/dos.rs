#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct ImageDosHeader {
    pub e_magic: u16,
    pub e_cblp: u16,
    pub e_cp: u16,
    pub e_crlc: u16,
    pub e_cparhdr: u16,
    pub e_minalloc: u16,
    pub e_maxalloc: u16,
    pub e_ss: u16,
    pub e_sp: u16,
    pub e_csum: u16,
    pub e_ip: u16,
    pub e_cs: u16,
    pub e_lfarlc: u16,
    pub e_ovno: u16,
    pub e_res: [u16; 4],
    pub e_oemid: u16,
    pub e_oeminfo: u16,
    pub e_res2: [u16; 10],
    pub e_lfanew: u32,
}

impl Default for ImageDosHeader {
    fn default() -> Self {
        Self {
            e_magic: 0x5A4D,
            e_cblp: 0x0090,
            e_cp: 0x0003,
            e_crlc: 0x0000,
            e_cparhdr: 0x0004,
            e_minalloc: 0x0000,
            e_maxalloc: 0xFFFF,
            e_ss: 0x0000,
            e_sp: 0x00B8,
            e_csum: 0x0000,
            e_ip: 0x0000,
            e_cs: 0x0000,
            e_lfarlc: 0x0040,
            e_ovno: 0x0000,
            e_res: [0x0000; 4],
            e_oemid: 0x0000,
            e_oeminfo: 0x0000,
            e_res2: [0x0000; 10],
            e_lfanew: 0,
        }
    }
}

impl ImageDosHeader {
    pub fn new() -> Self {
        Default::default()
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(64);
        
        bytes.extend(&self.e_magic.to_le_bytes());
        bytes.extend(&self.e_cblp.to_le_bytes());
        bytes.extend(&self.e_cp.to_le_bytes());
        bytes.extend(&self.e_crlc.to_le_bytes());
        bytes.extend(&self.e_cparhdr.to_le_bytes());
        bytes.extend(&self.e_minalloc.to_le_bytes());
        bytes.extend(&self.e_maxalloc.to_le_bytes());
        bytes.extend(&self.e_ss.to_le_bytes());
        bytes.extend(&self.e_sp.to_le_bytes());
        bytes.extend(&self.e_csum.to_le_bytes());
        bytes.extend(&self.e_ip.to_le_bytes());
        bytes.extend(&self.e_cs.to_le_bytes());
        bytes.extend(&self.e_lfarlc.to_le_bytes());
        bytes.extend(&self.e_ovno.to_le_bytes());
        
        for &res in &self.e_res {
            bytes.extend(&res.to_le_bytes());
        }
        
        bytes.extend(&self.e_oemid.to_le_bytes());
        bytes.extend_from_slice(&self.e_oeminfo.to_le_bytes());
        
        for &res2 in &self.e_res2 {
            bytes.extend_from_slice(&res2.to_le_bytes());
        }
        
        bytes.extend_from_slice(&self.e_lfanew.to_le_bytes());
        
        bytes
    }
}

#[derive(Debug, Clone)]
pub struct DosHeader {
    header: ImageDosHeader,
    stub: Vec<u8>,
}

impl Default for DosHeader {
    fn default() -> Self {
        Self {
            header: Default::default(),
            stub: vec![
                0x0E, 0x1F, 0xBA, 0x0E, 0x00, 0xB4, 0x09, 0xCD, 0x21, 0xB8, 0x01, 0x4C, 0xCD, 0x21,
                0x54, 0x68, 0x69, 0x73, 0x20, 0x70, 0x72, 0x6F, 0x67, 0x72, 0x61, 0x6D, 0x20, 0x63,
                0x61, 0x6E, 0x6E, 0x6F, 0x74, 0x20, 0x62, 0x65, 0x20, 0x72, 0x75, 0x6E, 0x20, 0x69,
                0x6E, 0x20, 0x44, 0x4F, 0x53, 0x20, 0x6D, 0x6F, 0x64, 0x65, 0x2E, 0x0D, 0x0D, 0x0A,
                0x24, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            ]
        }
    }
}

impl DosHeader {
    pub fn new() -> Self {
        Default::default()
    }

    pub fn with_e_lfanew(mut self, e_lfanew: u32) -> Self {
        self.header.e_lfanew = e_lfanew;
        self
    }

    pub fn with_stub(mut self, stub: Vec<u8>) -> Self {
        self.stub = stub;
        self
    }

    pub fn len(&self) -> usize {
        std::mem::size_of::<ImageDosHeader>() + self.stub.len()
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut result = self.header.to_bytes();
        result.extend(&self.stub);
    
        result
    }
}