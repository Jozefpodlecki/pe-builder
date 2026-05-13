use crate::pe::*;

pub struct LayoutCalculator<T: PeType> {
    num_sections: usize,
    file_alignment: u32,
    section_alignment: u32,
    headers_size: u32,
    _arch: std::marker::PhantomData<T>,
}

impl<T: PeType> LayoutCalculator<T> {
    pub fn new(num_sections: usize, file_alignment: u32, section_alignment: u32) -> Self {
        Self {
            num_sections,
            file_alignment,
            section_alignment,
            headers_size: 0,
            _arch: std::marker::PhantomData,
        }
    }

    fn align_up(&self, value: u32, alignment: u32) -> u32 {
        if alignment == 0 {
            return value;
        }
        (value + alignment - 1) / alignment * alignment
    }

    fn calculate_headers_size(&mut self) {
        let dos_size = 0x40;
        let pe_signature_size = 0x4;
        let file_header_size = 0x14;
        let optional_header_size = T::OPTIONAL_HEADER_SIZE as u32;
        let section_headers_size = self.num_sections as u32 * 0x28;
        
        self.headers_size = dos_size 
            + pe_signature_size 
            + file_header_size 
            + optional_header_size 
            + section_headers_size;
        
        self.headers_size = self.align_up(self.headers_size, self.file_alignment);
    }

    fn calculate_raw_size(&self, section: &Section) -> u32 {
        let data_size = section.data.len() as u32;
        self.align_up(data_size, self.file_alignment)
    }

    fn calculate_virtual_size(&self, section: &Section) -> u32 {
        if section.virtual_size > 0 {
            return self.align_up(section.virtual_size, self.section_alignment);
        }
        
        let data_size = section.data.len() as u32;
        self.align_up(data_size, self.section_alignment)
    }

    fn update_section_layout(&self, section: &mut Section, raw_offset: u32, virtual_address: u32) {
        section.raw_size = self.calculate_raw_size(section);
        section.virtual_size = self.calculate_virtual_size(section);
        section.raw_offset = raw_offset;
        section.virtual_address = virtual_address;
    }

    pub fn calculate(&mut self, sections: &mut Sections) {
        self.calculate_headers_size();
        
        let mut raw_offset = self.headers_size;
        let mut virtual_address = self.align_up(self.headers_size, self.section_alignment);
        
        for section in sections.iter_mut() {
            let current_raw_offset = raw_offset;
            
            let current_virtual_address = if section.virtual_address != 0 {
                section.virtual_address
            } else {
                virtual_address
            };
            
            self.update_section_layout(section, current_raw_offset, current_virtual_address);
            
            raw_offset += section.raw_size;
            virtual_address = current_virtual_address + section.virtual_size;
        }
    }
    
    pub fn headers_size(&self) -> u32 {
        self.headers_size
    }
}