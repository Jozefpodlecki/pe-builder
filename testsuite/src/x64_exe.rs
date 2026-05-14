use std::process::Command;

use pe_builder::*;

fn create() -> PeBuilder<pe_builder::X64Exe> {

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

    let dll_characteristics = DllCharacteristicsBuilder::new()
        .terminal_server_aware()
        .nx_compat()
        .dynamic_base()
        .high_entropy_va()
        .build();

    let file_characteristics = FileCharacteristicsBuilder::new()
        .executable_image()
        .large_address_aware()
        .build();

    let records = vec![
        RichRecord {
            product: 0,
            build: 0,
            count: 1
        },
        RichRecord {
            product: 258,
            build: 30159,
            count: 1
        }
    ];

    let builder = PeBuilder::x64_exe()
        .with_subsystem_version(6, 0)
        .with_linker_version(14, 29)
        .with_subsystem(Subsystem::WindowsCui as u16)
        .with_dll_characteristics(dll_characteristics)
        .with_characteristics(file_characteristics)
        .section(section)
        .with_rich_header(records, 0x8A541FBF, 2)
        .with_entry_point(0x1000);

    builder
}

pub async fn create_and_run() {

    let current_exe = std::env::current_exe().unwrap();
    let current_dir = current_exe.parent().unwrap().to_owned();
    let file_path: std::path::PathBuf = current_dir.join("test.exe");

    let result = create()
        .build_and_save(&file_path).await;

    // let file_path: std::path::PathBuf = r#"C:\repos\asm_exercises\bin\empty.exe"#.into();

    if let Err(err) = result {
        println!("Error whilst building: {}", err);
        return;
    }

    if !file_path.exists() {
        println!("Could not find file {}", file_path.display());
        return;
    }

    if let Err(err) = Command::new(file_path.as_os_str()).spawn() {
        println!("Error whilst spawning process: {}", err);
        println!("Path: {}", file_path.display());
        return;
    }
}