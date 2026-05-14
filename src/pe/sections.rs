use core::fmt;

use crate::pe::*;

#[derive(Debug, Clone)]
pub struct Section {
    pub name: Vec<u8>,
    pub data: Vec<u8>,
    pub characteristics: u32,
    pub virtual_address: u32,
    pub virtual_size: u32,
    pub raw_size: u32,
    pub raw_offset: u32,
}

impl fmt::Display for Section {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = String::from_utf8_lossy(&self.name).trim_end_matches('\0').to_string();
        write!(
            f,
            "{}: VA=0x{:X}, VS=0x{:X}, RO=0x{:X}, RS=0x{:X}, flags=0x{:X}",
            name,
            self.virtual_address,
            self.virtual_size,
            self.raw_offset,
            self.raw_size,
            self.characteristics
        )
    }
}

#[derive(Debug, Default, Clone)]
pub struct Sections(Vec<Section>);

impl Sections {
    pub fn new() -> Self {
        Self(Vec::new())
    }
    
    pub fn push(&mut self, section: Section) {
        self.0.push(section);
    }
    
    pub fn len(&self) -> usize {
        self.0.len()
    }
    
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    
    pub fn get(&self, index: usize) -> Option<&Section> {
        self.0.get(index)
    }
    
    pub fn get_mut(&mut self, index: usize) -> Option<&mut Section> {
        self.0.get_mut(index)
    }
    
    pub fn iter(&self) -> std::slice::Iter<'_, Section> {
        self.0.iter()
    }
    
    pub fn iter_mut(&mut self) -> std::slice::IterMut<'_, Section> {
        self.0.iter_mut()
    }
    
    pub fn first(&self) -> Option<&Section> {
        self.0.first()
    }
    
    pub fn last(&self) -> Option<&Section> {
        self.0.last()
    }
    
    pub fn by_name(&self, name: &[u8]) -> Option<&Section> {
        self.0.iter().find(|s| s.name == name)
    }
    
    pub fn into_inner(self) -> Vec<Section> {
        self.0
    }

    pub fn padding_before_sections(&self, current_len: usize) -> Vec<u8> {
        if let Some(first) = self.first() {
            let raw_offset = first.raw_offset as usize;
            if current_len < raw_offset {
                let padding_len = raw_offset - current_len;
                return vec![0u8; padding_len];
            }
        }
        Vec::new()
    }
    
    pub fn section_data_aligned(&self, file_alignment: u32) -> Vec<u8> {
        let mut data = Vec::new();
        
        for section in self.0.iter() {
            data.extend(&section.data);
            
            let remainder = section.data.len() as u32 % file_alignment;
            if remainder != 0 {
                let padding = file_alignment - remainder;
                data.extend(vec![0u8; padding as usize]);
            }
        }
        
        data
    }
    
    // Helper for layout calculation
    pub fn calculate_layout(&mut self, file_alignment: u32, section_alignment: u32, headers_size: u32) {
        let mut raw_offset = headers_size;
        let mut virtual_address = section_alignment;
        
        for section in self.0.iter_mut() {
            let data_size = section.data.len() as u32;
            section.raw_size = (data_size + file_alignment - 1) / file_alignment * file_alignment;
            section.raw_offset = raw_offset;
            
            if section.virtual_address == 0 {
                section.virtual_address = virtual_address;
            } else {
                virtual_address = section.virtual_address;
            }
            
            raw_offset += section.raw_size;
            virtual_address += (section.virtual_size + section_alignment - 1) / section_alignment * section_alignment;
        }
    }
    
    // Get size_of_code (.text sections)
    pub fn size_of_code(&self) -> u32 {
        self.0
            .iter()
            .filter(|s| s.characteristics & 0x00000020 != 0)
            .map(|s| s.raw_size)
            .sum()
    }
    
    // Get size_of_initialized_data (.data, .rdata sections)
    pub fn size_of_initialized_data(&self) -> u32 {
        self.0
            .iter()
            .filter(|s| s.characteristics & 0x00000040 != 0)
            .map(|s| s.raw_size)
            .sum()
    }
    
    // Get base_of_code (first code section's RVA)
    pub fn base_of_code(&self) -> u32 {
        self.0
            .iter()
            .find(|s| s.characteristics & 0x00000020 != 0)
            .map(|s| s.virtual_address)
            .unwrap_or(0)
    }
    
    // Get size_of_image (total virtual size)
    pub fn size_of_image(&self, section_alignment: u32) -> u32 {
        self.0
            .last()
            .map(|s| {
                let aligned_size = (s.virtual_size + section_alignment - 1) / section_alignment * section_alignment;
                s.virtual_address + aligned_size
            })
            .unwrap_or(section_alignment)
    }

    pub fn validate_not_empty(&self) -> Result<(), PeBuilderError> {
        if self.0.is_empty() {
            Err(PeBuilderError::NoSections)
        } else {
            Ok(())
        }
    }
    
    pub fn validate_entry_point<T: PeType>(&self, entry_point_rva: u32, image_base: T::Size) -> Result<(), PeBuilderError> {
        
        if T::ENTRYPOINT_OPTIONAL && entry_point_rva == 0 {
            return Ok(())
        }

        let has_valid_section = self.0.iter().any(|section| {
            let section_start = section.virtual_address;
            let section_end = section_start + section.virtual_size;
            entry_point_rva >= section_start && entry_point_rva < section_end
        });
        
        if !has_valid_section {
            Err(PeBuilderError::InvalidEntryPoint(entry_point_rva))
        } else {
            Ok(())
        }
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::new();
        
        for section in self.0.iter() {
            let mut header = vec![0u8; 40];
            
            let name_bytes = &section.name;
            let name_len = name_bytes.len().min(8);
            header[..name_len].copy_from_slice(&name_bytes[..name_len]);
            
            header[8..12].copy_from_slice(&section.virtual_size.to_le_bytes());
            header[12..16].copy_from_slice(&section.virtual_address.to_le_bytes());
            header[16..20].copy_from_slice(&section.raw_size.to_le_bytes());
            header[20..24].copy_from_slice(&section.raw_offset.to_le_bytes());
            header[36..40].copy_from_slice(&section.characteristics.to_le_bytes());
            
            out.extend(header);
        }
        
        out
    }
}

impl From<Vec<Section>> for Sections {
    fn from(sections: Vec<Section>) -> Self {
        Self(sections)
    }
}

impl Into<Vec<Section>> for Sections {
    fn into(self) -> Vec<Section> {
        self.0
    }
}