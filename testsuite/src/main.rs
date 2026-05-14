use std::path::{Path, PathBuf};

use tokio::io::AsyncReadExt;
use anyhow::Result;
use pelite::{image::IMAGE_DOS_HEADER, pe::Pe, pe64::PeFile, util::AlignTo};

mod x64_exe;
mod x86_exe;
mod x64_dll;
mod x86_dll;

async fn inspect_exec(file_path: &Path) -> Result<()> {
    let mut file = tokio::fs::File::open(file_path).await?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes).await?;
    println!("from_bytes");
    let dos = unsafe { &*(bytes.as_ptr() as *const IMAGE_DOS_HEADER) };
    println!("aligned {}", bytes.as_ptr().aligned_to(4));
    println!("aligned e_lfanew 0x{:X} {}", dos.e_lfanew, dos.e_lfanew.aligned_to(4));
    let file = PeFile::from_bytes(&bytes)?;

    println!("SubsystemVersion {:?}", file.optional_header().SubsystemVersion);
    println!("ImageVersion {:?}", file.optional_header().ImageVersion);
    println!("LinkerVersion {:?}", file.optional_header().LinkerVersion);
    println!("LoaderFlags {:?}", file.optional_header().LoaderFlags);
    println!("Subsystem 0x{:X}", file.optional_header().Subsystem);
    println!("AddressOfEntryPoint 0x{:X}", file.optional_header().AddressOfEntryPoint);
    println!("ImageBase 0x{:X}", file.optional_header().ImageBase);
    println!("DllCharacteristics 0x{:X}", file.optional_header().DllCharacteristics);
    println!("Characteristics 0x{:X}", file.file_header().Characteristics);

    let rich = file.rich_structure().unwrap();
    println!("checksum 0x{:X}", rich.checksum());
    println!("rich.records().len() {}", rich.records().len());
    // rich.image()

    for entry in rich.records() {
        println!("{} {} {}", entry.product, entry.build, entry.count);;
    }

    for (index, data_dir) in file.data_directory().iter().enumerate() {
        println!("{} 0x{:X} 0x{:X}", index, data_dir.VirtualAddress, data_dir.Size);
    }

    for section in file.section_headers() {
        // println!("{} 0x{:X} 0x{:X} 0x{:X}", section.name().unwrap(), section.VirtualAddress, section.VirtualSize, section.SizeOfRawData);
        // let bytes = file.get_section_bytes(section).unwrap();
        // let compressed = zstd::encode_all(bytes, 13)?;
        // println!("{}", hex::encode(compressed));
    }

    Ok(())
}

#[tokio::main]
async fn main() -> Result<()> {

    // if let Err(err) = inspect_exec(&file_path).await {
    //     println!("{err}");
    // }
  
    
    // x64_exe::create_and_run().await;
    x64_dll::create_and_load().await;

    Ok(())
}
