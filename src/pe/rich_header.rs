use std::mem;

pub const DANS_MARKER: u32 = 0x536e6144;
pub const RICH_MARKER: u32 = 0x68636952;

#[derive(Debug, Default, Clone)]
pub struct RichRecord {
    pub build: u16,
    pub product: u16,
    pub count: u32,
}

#[derive(Debug, Default, Clone)]
pub enum RichHeaderSource {
    #[default]
    None,
    Raw(Vec<u8>),
    Structured {
        xor_key: u32,
        records: Vec<RichRecord>,
        length: usize
    }
}

#[derive(Debug, Default, Clone)]
pub struct RichHeader(RichHeaderSource);

impl RichHeader {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn structured(mut self, records: Vec<RichRecord>, xor_key: u32, length: usize) -> Self {
        self.0 = RichHeaderSource::Structured { xor_key, records, length };
        self
    }

    pub fn raw(mut self, bytes: Vec<u8>) -> Self {
        self.0 = RichHeaderSource::Raw(bytes);
        self
    }

    fn calculate_checksum(&self, records: &[RichRecord], dos_stub: &[u8]) -> u32 {
         let mut csum = dos_stub.len() as u32;
    
        let dwords = dos_stub.chunks_exact(4).map(|chunk| {
            u32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]])
        });
        
        let mut i = 0;
        for (pos, dword) in dwords.enumerate() {
            let bytes = if pos * 4 == 0x3c {
                [0u8; 4]  // Zero out e_lfanew
            } else {
                dword.to_le_bytes()
            };
            
            csum = csum.wrapping_add((bytes[0] as u32).rotate_left(i + 0));
            csum = csum.wrapping_add((bytes[1] as u32).rotate_left(i + 1));
            csum = csum.wrapping_add((bytes[2] as u32).rotate_left(i + 2));
            csum = csum.wrapping_add((bytes[3] as u32).rotate_left(i + 3));
            i += 4;
        }
        
        for record in records {
            let value = (record.product as u32) << 16 | (record.build as u32);
            csum = csum.wrapping_add(value.rotate_left(record.count));
        }
        
        csum
    }

    pub fn len(&self) -> usize {
        match &self.0 {
            RichHeaderSource::None => 0,
            RichHeaderSource::Raw(items) => items.len(),
            RichHeaderSource::Structured{ xor_key, records, length } => *length,
        }
    }

    pub fn to_bytes(&self) -> Vec<u8> {

        match &self.0 {
            RichHeaderSource::None => return Vec::new(),
            RichHeaderSource::Raw(items) => items.clone(),
            RichHeaderSource::Structured{ xor_key, records, .. } => {

                let xor_key = *xor_key;
                let n = records.len();
                
                let total_size = ((xor_key / 32) % 3 + n as u32) * 8 + 0x20;
                let total_len = (total_size / 4) as usize;
                
                let mut image = vec![0u32; total_len];
                
                image[0] = DANS_MARKER ^ xor_key;
                image[1] = xor_key;
                image[2] = xor_key;
                image[3] = xor_key;
                
                for (i, record) in records.iter().enumerate() {
                    let value = (record.product as u32) << 16 | (record.build as u32);
                    image[i * 2 + 4] = value ^ xor_key;
                    image[i * 2 + 5] = record.count ^ xor_key;
                }
                
                image[n * 2 + 4] = RICH_MARKER;
                image[n * 2 + 5] = xor_key;
                
                for i in n * 2 + 6..image.len() {
                    image[i] = 0;
                }
                
                let mut bytes = Vec::new();
                for &dword in &image {
                    bytes.extend_from_slice(&dword.to_le_bytes());
                }
                
                bytes
            },
        }
    }
}