#[derive(Debug, Default, Clone)]
pub struct FileHeader {
    pub number_of_sections: u16,
    pub timestamp: u32,
    pub machine: u16,
    pub characteristics: u16,
    pub optional_header_size: u16,
}

impl FileHeader {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut pe = Vec::new();
        let signature = b"PE\0\0";
        let pointer_to_symbol_table: u32 = 0;
        let number_of_symbols: u32 = 0;

        pe.extend_from_slice(signature);
        pe.extend(&self.machine.to_le_bytes());
        pe.extend(&self.number_of_sections.to_le_bytes());
        pe.extend(&self.timestamp.to_le_bytes());
        pe.extend(&pointer_to_symbol_table.to_le_bytes());
        pe.extend(&number_of_symbols.to_le_bytes());
        pe.extend(&self.optional_header_size.to_le_bytes());
        pe.extend(&self.characteristics.to_le_bytes());
     
        pe
    }
}