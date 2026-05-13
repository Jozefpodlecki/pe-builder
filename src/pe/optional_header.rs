use std::fmt::Debug;

use crate::pe::*;

#[derive(Debug, Clone)]
pub struct OptionalHeader<T: PeType> {
    pub entry_point: u32,
    pub image_base: T::Size,
    pub section_alignment: u32,
    pub file_alignment: u32,
    pub linker_version: ImageVersion<u8>,
    pub os_version: ImageVersion<u16>,
    pub image_version: ImageVersion<u16>,
    pub subsystem_version: ImageVersion<u16>,
    pub subsystem: u16,
    pub dll_characteristics: u16,
    pub stack_reserve_size: T::Size,
    pub stack_commit_size: T::Size,
    pub heap_reserve_size: T::Size,
    pub heap_commit_size: T::Size,
    pub size_of_headers: u32,
    pub number_of_rva_and_sizes: u32,
    pub data_directories: [ImageDataDirectory; 16]
}

impl<T: PeType> Default for OptionalHeader<T> {
    fn default() -> Self {
        Self {
            entry_point: 0,
            image_base: <T::Size as Default>::default(),
            section_alignment: 0x1000,
            file_alignment: 0x200,
            linker_version: Default::default(),
            os_version: Default::default(),
            image_version: Default::default(),
            subsystem_version: Default::default(),
            subsystem: 0,
            dll_characteristics: 0,
            stack_reserve_size: <T::Size as Default>::default(),
            stack_commit_size: <T::Size as Default>::default(),
            heap_reserve_size: <T::Size as Default>::default(),
            heap_commit_size: <T::Size as Default>::default(),
            size_of_headers: 0,
            number_of_rva_and_sizes: 16,
            data_directories: [ImageDataDirectory::default(); 16]
        }
    }
}

impl<T: PeType> OptionalHeader<T> {
    // pub fn new(
    //     sections: &Sections,
    //     entry_point: u32,
    //     image_base: T::Size,
    //     file_alignment: u32,
    //     section_alignment: u32,
    //     subsystem: u16,
    //     dll_characteristics: u16,
    //     stack_reserve_size: T::Size,
    //     stack_commit_size: T::Size,
    //     heap_reserve_size: T::Size,
    //     heap_commit_size: T::Size,
    //     headers_size: u32,
    //     image_version: ImageVersion<u16>,
    //     linker_version: ImageVersion<u8>,
    //     os_version: ImageVersion<u16>,
    //     subsystem_version: ImageVersion<u16>,
    //     number_of_rva_and_sizes: u32,
    //     data_directories: [ImageDataDirectory; 16],
    // ) -> Self {
    //     Self {
    //         size_of_code: sections.size_of_code(),
    //         size_of_init_data: sections.size_of_initialized_data(),
    //         base_of_code: sections.base_of_code(),
    //         size_of_image: sections.size_of_image(section_alignment),
    //     }
    // }

    pub fn to_bytes(&self, sections: &Sections) -> Vec<u8> {
        let mut opt = Vec::new();
        let bss_size = 0u32;
        let win32_version_value = 0u32;
        let checksum = 0u32;
        let loader_flags = 0u32;

        opt.extend(T::MAGIC.to_le_bytes());        
        opt.extend([self.linker_version.major, self.linker_version.minor]);
        opt.extend(sections.size_of_code().to_le_bytes());
        opt.extend(sections.size_of_initialized_data().to_le_bytes());
        opt.extend(bss_size.to_le_bytes());
        opt.extend(self.entry_point.to_le_bytes());
        opt.extend(sections.base_of_code().to_le_bytes());
        opt.extend(self.image_base.to_le_bytes());
        opt.extend(self.section_alignment.to_le_bytes());
        opt.extend(self.file_alignment.to_le_bytes());
        opt.extend(self.os_version.major.to_le_bytes());
        opt.extend(self.os_version.minor.to_le_bytes());
        opt.extend(self.image_version.major.to_le_bytes());
        opt.extend(self.image_version.minor.to_le_bytes());
        opt.extend(self.subsystem_version.major.to_le_bytes());
        opt.extend(self.subsystem_version.minor.to_le_bytes());
        opt.extend(win32_version_value.to_le_bytes());
        opt.extend(sections.size_of_image(self.section_alignment).to_le_bytes());
        opt.extend(self.size_of_headers.to_le_bytes());
        opt.extend(checksum.to_le_bytes());
        opt.extend(self.subsystem.to_le_bytes());
        opt.extend(self.dll_characteristics.to_le_bytes());
        opt.extend(self.stack_reserve_size.to_le_bytes());
        opt.extend(self.stack_commit_size.to_le_bytes());
        opt.extend(self.heap_reserve_size.to_le_bytes());
        opt.extend(self.heap_commit_size.to_le_bytes());
        opt.extend(loader_flags.to_le_bytes());
        opt.extend(self.number_of_rva_and_sizes.to_le_bytes());

        for dir in self.data_directories.iter() {
            opt.extend(dir.to_bytes());
        }
        
        opt
    }
}