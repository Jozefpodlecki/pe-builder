
use std::path::Path;
use anyhow::Result;
use chrono::{DateTime, Utc};
use tokio::fs;

use crate::pe::{FileHeader, layout, data_directory::{DataDirectoryBuilder, ImageDataDirectory}, dos, optional_header::{self, *}, rich_header::{RichHeader, RichRecord}, *};

use dos::DosHeader;
use layout::LayoutCalculator;

pub struct AddSectionArgs {
    pub name: SectionName,
    pub data: Vec<u8>,
    pub virtual_address: u32,
    pub virtual_size: u32,
    pub characteristics: SectionFlags,
}

pub struct SectionName(Vec<u8>);

impl SectionName {
    pub fn from_str(name: &str) -> Self {
        Self(name.as_bytes().to_vec())
    }

    pub fn from_bytes(bytes: &[u8]) -> Self {
        Self(bytes.to_vec())
    }
}

#[derive(Debug, Clone)]
pub struct PeBuilder<T: PeType> {
    pub(crate) file_header: FileHeader,
    pub(crate) optional_header: OptionalHeader<T>,
    pub(crate) sections: Sections,
    pub(crate) dos_header: DosHeader,
    pub(crate) rich_header: RichHeader
}

impl PeBuilder<X64Exe> {
    pub fn x64_exe() -> Self {
        let mut builder = Self::new();
        builder.file_header.machine = X64Exe::MACHINE;
        builder.file_header.characteristics = X64Exe::FILE_CHARACTERISTICS;
        builder.optional_header.image_base = X64Exe::default_image_base();
        builder
    }
}

impl PeBuilder<X64Dll> {
    pub fn x64_dll() -> Self {
        let mut builder = Self::new();
        builder.file_header.machine = X64Dll::MACHINE;
        builder.file_header.characteristics = X64Dll::FILE_CHARACTERISTICS;
        builder.optional_header.image_base = X64Dll::default_image_base();
        builder
    }
}

impl PeBuilder<X86Exe> {
    pub fn x86_exe() -> Self {
        let mut builder = Self::new();
        builder.file_header.machine = X86Exe::MACHINE;
        builder.file_header.characteristics = X86Exe::FILE_CHARACTERISTICS;
        builder.optional_header.image_base = X86Exe::default_image_base();
        builder
    }
}

impl PeBuilder<X86Dll> {
    pub fn x86_dll() -> Self {
        let mut builder = Self::new();
        builder.file_header.machine = X86Dll::MACHINE;
        builder.file_header.characteristics = X86Dll::FILE_CHARACTERISTICS;
        builder.optional_header.image_base = X86Dll::default_image_base();
        builder
    }
}

impl<T: PeType> PeBuilder<T> {
    pub fn new() -> Self {
        Self {
            file_header: FileHeader::new(),
            optional_header: OptionalHeader::<T>::default(),
            sections: Sections::new(),
            dos_header: DosHeader::new(),
            rich_header: RichHeader::new(),
        }
    }

    pub fn with_characteristics(mut self, flags: u16) -> Self {
        self.file_header.characteristics = flags;
        self
    }

    pub fn with_dll_characteristics(mut self, flags: u16) -> Self {
        self.optional_header.dll_characteristics = flags;
        self
    }

    pub fn with_number_of_rva_and_sizes(mut self, count: u32) -> Self {
        self.optional_header.number_of_rva_and_sizes = count;
        self
    }

    pub fn with_image_version(mut self, major: u16, minor: u16) -> Self {
        self.optional_header.image_version = ImageVersion { major, minor };
        self
    }

    pub fn with_linker_version(mut self, major: u8, minor: u8) -> Self {
        self.optional_header.linker_version = ImageVersion { major, minor };
        self
    }

    pub fn with_os_version(mut self, major: u16, minor: u16) -> Self {
        self.optional_header.os_version = ImageVersion { major, minor };
        self
    }

    pub fn with_subsystem_version(mut self, major: u16, minor: u16) -> Self {
        self.optional_header.subsystem_version = ImageVersion { major, minor };
        self
    }

    pub fn section(mut self, args: AddSectionArgs) -> Self {
        self.file_header.number_of_sections += 1;
        self.sections.push(Section {
            name: args.name.0,
            data: args.data,
            characteristics: args.characteristics.into(),
            virtual_address: args.virtual_address,
            virtual_size: args.virtual_size,
            raw_size: 0,
            raw_offset: 0,
        });
        self
    }

    pub fn with_rich_header(mut self, records: Vec<RichRecord>, xor_key: u32, length: usize) -> Self {
        self.rich_header = self.rich_header.structured(records, xor_key, length);
        self
    }

    pub fn with_rich_header_raw(mut self, bytes: &[u8]) -> Self {
        self.rich_header = self.rich_header.raw(bytes.into());
        self
    }

    pub fn with_image_base(mut self, image_base: T::Size) -> Self {
        self.optional_header.image_base = image_base;
        self
    }

    pub fn with_data_directories(mut self, data_directories: [ImageDataDirectory; 16]) -> Self {
        self.optional_header.data_directories = data_directories;
        self
    }

    pub fn with_data_directory(mut self, index: usize, rva: u32, size: u32) -> Self {
        self.optional_header.data_directories[index] = ImageDataDirectory::new(rva, size);

        self
    }

    pub fn with_export_directory(mut self, rva: u32, size: u32) -> Self {
        self.optional_header.data_directories[data_directory_index::EXPORT] = ImageDataDirectory::new(rva, size);
        self
    }

    pub fn with_import_directory(mut self, rva: u32, size: u32) -> Self {
        self.optional_header.data_directories[data_directory_index::IMPORT] = ImageDataDirectory::new(rva, size);
        self
    }

    pub fn with_file_alignment(mut self, alignment: u32) -> Self {
        self.optional_header.file_alignment = alignment;
        self
    }
    
    pub fn with_section_alignment(mut self, alignment: u32) -> Self {
        self.optional_header.section_alignment = alignment;
        self
    }
    
    pub fn with_subsystem(mut self, subsystem: u16) -> Self {
        self.optional_header.subsystem = subsystem;
        self
    }
    
    pub fn with_stack_reserve(mut self, size: T::Size) -> Self {
        self.optional_header.stack_reserve_size = size;
        self
    }
    
    pub fn with_stack_commit(mut self, size: T::Size) -> Self {
        self.optional_header.stack_commit_size = size;
        self
    }
    
    pub fn with_heap_reserve(mut self, size: T::Size) -> Self {
        self.optional_header.heap_reserve_size = size;
        self
    }
    
    pub fn with_heap_commit(mut self, size: T::Size) -> Self {
        self.optional_header.heap_commit_size = size;
        self
    }

    pub fn with_timestamp(mut self, timestamp: DateTime<Utc>) -> Self {
        self.file_header.timestamp = timestamp.timestamp() as u32;
        self
    }

    pub fn with_timestamp_unix(mut self, timestamp: u32) -> Self {
        self.file_header.timestamp = timestamp;
        self
    }

    pub fn with_entry_point(mut self, rva: u32) -> Self {
        self.optional_header.entry_point = rva;
        self
    }

    pub async fn build_and_save<P: AsRef<Path>>(mut self, path: P) -> Result<()> {
        let contents = self.build()?;
        fs::write(path, contents).await?;
        Ok(())
    }

    fn align_up(v: usize, a: usize) -> usize {
        (v + a - 1) & !(a - 1)
    }

    pub fn build(mut self) -> Result<Vec<u8>, PeBuilderError> {

        self.sections.validate_not_empty()?;

        if self.file_header.characteristics == 0 {
            return Err(PeBuilderError::MissingField("file characteristics"));
        }
        
        if self.optional_header.dll_characteristics == 0 {
            return Err(PeBuilderError::MissingField("dll characteristics"));
        }

        if self.optional_header.subsystem == 0 {
            return Err(PeBuilderError::MissingField("subsystem"));
        }

        //   let file_alignment = self.optional_header.file_alignment as usize;
        // let section_alignment = self.optional_header.section_alignment as usize;

        // let rich_bytes = self.rich_header.to_bytes();
        // let pe_offset = Self::align_up(self.dos_header.len() + rich_bytes.len(), file_alignment) as u32;
        // self.dos_header = self.dos_header.with_e_lfanew(pe_offset);
        // let dos_bytes = self.dos_header.to_bytes();

        let pe_offset = (self.dos_header.len() + self.rich_header.len()) as u32;
        self.dos_header = self.dos_header.with_e_lfanew(pe_offset);
        let dos_bytes = self.dos_header.to_bytes();
        let rich_bytes = self.rich_header.to_bytes();

        self.file_header.optional_header_size = T::OPTIONAL_HEADER_SIZE;
        
        let mut layout = LayoutCalculator::<T>::new(
            self.sections.len(),
            self.optional_header.file_alignment,
            self.optional_header.section_alignment,
        );
        layout.calculate(&mut self.sections);
        self.optional_header.size_of_headers = layout.headers_size();

        self.sections.validate_entry_point::<T>(self.optional_header.entry_point, self.optional_header.image_base)?;
        
        let mut result = Vec::new();
        
        result.extend(dos_bytes);
        result.extend(rich_bytes);
        result.extend(self.file_header.to_bytes());
        result.extend(self.optional_header.to_bytes(&self.sections));
        result.extend(self.sections.to_bytes());
        let padding = self.sections.padding_before_sections(result.len());
        result.extend(padding);
        let section_data = self.sections.section_data_aligned(self.optional_header.file_alignment);
        result.extend(section_data);

        Ok(result)
    }
}