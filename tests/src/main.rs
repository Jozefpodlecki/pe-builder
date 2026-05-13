use std::process::Command;

use pe_builder::{AddSectionArgs, PeBuilder, SectionFlags, SectionName};

#[tokio::main]
async fn main() {

    let code_bytes: Vec<u8> = vec![
        0x48, 0x31, 0xC0,  // xor rax, rax
        0xC3,              // ret
    ];

    let section = AddSectionArgs {
        name: SectionName::from_str(".text"),
        data: code_bytes,
        virtual_address: 0,
        virtual_size: 0,
        characteristics: SectionFlags::text(),
    };

    let current_exe = std::env::current_exe().unwrap();
    let current_dir = current_exe.parent().unwrap().to_owned();
    let path = current_dir.join("test.exe");

    let result = PeBuilder::x64_exe()
        .section(section)
        .with_entry_point(0x1000)
        .build_and_save(&path).await;

    if let Err(err) = result {
        println!("Error whilst building: {}", err);
        return;
    }

    if !path.exists() {
        println!("Could not find file {}", path.display());
        return;
    }

    if let Err(err) = Command::new(path.as_os_str()).spawn() {
        println!("{}", err);
        return;
    }
}
