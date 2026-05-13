use thiserror::Error;

#[derive(Error, Debug)]
pub enum PeBuilderError {
    #[error("No sections defined in the PE file")]
    NoSections,
    
    #[error("Invalid entry point 0x{0:X}: does not fall within any section")]
    InvalidEntryPoint(u32),
    
    #[error("Missing required field: {0}")]
    MissingField(&'static str),
    
    #[error("Invalid alignment: file_alignment ({0}) must be power of 2 and <= section_alignment ({1})")]
    InvalidAlignment(u32, u32),
    
    #[error("Section name '{0:?}' is too long (max 8 bytes)")]
    SectionNameTooLong(Vec<u8>),
    
    #[error("Duplicate section name: {0:?}")]
    DuplicateSectionName(Vec<u8>),
    
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    
    #[error("Failed to parse: {0}")]
    Parse(String),
}