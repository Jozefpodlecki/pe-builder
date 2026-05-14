use std::{io::Cursor, os::windows::ffi::OsStrExt};

use pe_builder::*;
use windows_sys::Win32::{Foundation::GetLastError, System::LibraryLoader::LoadLibraryExW};

pub const TEXT_SECTION: &str = "28b52ffd0060d549000a96801f55509815a703030df33523fc315a6ef521d1702d4b09dde541d9e1fd3c8a53446cf10075b4fd41b03bb215e6d19a6bc1bbd55b29b723955fabb8624c47b0b61022c2bc6cf59fa8458ab4ac8654bd099764167bd42405d401e101e70119b566befd340e10330d93460ef676ce5f9a30ee4948c6ad73f6220457b93e4f25956bdb39d71b042798511664300ad79b0e494ba16ece5e7cc055ae4f1597cab5fd2fc2288cbae9904129d4fd69d42066970ffc40b5e77aeb3f84d9db3225e0163457a0fedfa2b7962d26bf0135883bc2f3e9a6e5dabadca9eb23fbe181abd38601a531596a1b3f487be9368fe7c4c96f67e8c197bbbfea090ca544f85b13701447b2a7f2b740b8e9e8373756f7b77ef00f4304ff2a1d86e084f96f24e841479823f07f636353a69c13d259425bf662b2defe9b07ece57224d3f9a1fd83c7e339f959ada49c90d9b884769344b77590e66d1d32e8f65ac2f8fe9bd3662b79f6873fbcae4d75bbcaf5f90fa344e5da62e60898e936695e07da50b77fd610cce3cc46b29f55839b8ef28eec3fcc7ff3b3ba3f2676230151ed519504ce71aeb73f8602fcc33278a9fdc34010d5fe552be05fc501fe5d37b006e66af4af62f83ff88f33abfbefc42dfc3f6ed083824bc864240d06a8a35f0505fecf6414ae46bfb500ef4a2dd716c6edf187b607b391244a1b469a69bbc8a0b47f30867b12aeb79fff612f67096da7ebb32a11fe2b20b0f5fd2b2a702e6709edff20520026d805a531c12c688e09664177984fb79c1fdabcdc7f102949392023f8d7dc2c95bf86099b3693508cbf468a4dfbaf09c23209c5c84c68ff312f8b4268a4f4ad3b0c7881ff1a2c2fb561a717fcd758f1529b3ca36e39760a6c8212900b3ac279e5feaf99ea6932fed0ee4096c5f7b332c0bb12000ff00c2b04fcab9660f0bf91c352699dbb1b51eff6b3546ca1e09ff5a47703c94b6d9839c2cfbaa127349ab77590478048dbfd80ec71fb8f7141ccbadb50dc16e004cd40695843e0de6d2beed4f5e11223cdb461e49104f0df6a00ff7c7f6b865b18e0017cebceea5c8dfed68f27e0027857e6fcd006a3fcad22b8e55b77564730d3fd5b3cd886ef5f09815b1de0327c60949d2fcedf06c9cb88b0a7d672c664e269eb73f5edff3a38abdb450e30d7dbdf8a8107c305265d68e79cbbc0393f34f7db0461d5fe5b54f47e1b1f5e6af3787fcc179cdcbf4d122fb579b9203a3643366da7321a880cbafddb5460d3c6d1c22e931a87a3ff9cd4b8b2a76a65c76a658f52b89efa513b56eb89fda83ec43c5573a0d7fbcb9420e6a95adab0daed5f868998ff1f56d335ec476d25678ea77f056c58000b283b4cf46fc3646febfcd0feddf611cbf90b0e3da17109ad725b8aabbbc1f604bba05a6e5b71b75c9ff187f68f9c10212133d912da4bc8a0dbb9ab4306a55125cbf7c22266180d22f6368eb9deca094e553d079887610de9c9310fb2d69e9c73fe69b4585dff4dfed38c61751d661e5338424e2e174a985b9522e63ca1c8056214e16b25c6a7c80925845174a4887982962228e1ae5c4bd80fed1f2369a61d238fa40dfba70c41cb2027342ea1bd2458f0b42b87f6dfc2626699ebad55b707f0fd2f243d6aff2f2505a83de682fc765d2aeadf3a9139286155ab2e1334037d9d328859d6fa41cc4dd2d29eaaa92d236969039134b57725d4fd5b47803d489a4ef68b40244d3784a4a52a1ef07f186e69bbd61a90666a3f95fff12d6d20d2c674bbfdb7b29877e548dad21cd296f6bfc2aadab96bd3216d69335d0749d3f5bf9252d5db3c5c3c625ecb5ad3ed7f05f544edff5887dbbfeb47cc533f6aff2b1efcaf9c9066533f6a3f9539e715ff5725e580a2e9ba84a89174e5fe76fd1575ce66c8c821d4f691b35184d5e57e1b3bab02195755acaec032e793d1cabc72f4df06103d4d808c36a4882f74eb8c328a31d7db53f9af9ac0578e723118dfbac3f2815102f0ad3bab164eb2803eddfaa9c4c29733056d579295c78653b92ab80124c1f1d86430b831d30a8f0f3993f61332aaad898cdaacd912a11555c7a6a03db3c112e114056c3dced86c87911f260649e8fc6b403b8a9e5075cebd1f51ed9c7b4e5e21f49233e75e10bbc3c80fc20f12eeda623ff45ff07f1be7e582e02e6e8670fdad8ea25da9b3c5060ff9b94d828f8ba4766d398b117ba9b691ec91c22e783bcb6d9d2d513927397731018fbc9cbb10f582fc1c65f121fb571ce048e51bdd84468c348093736bc9cb815178bc7fe582110b4b543093ec6044049cfcaf88e0e4dcfa24fc6790b03bd692c7e3e58460476eaf650e1974bbf5cf28f18052d8000c1120a514b63824ce3cbdd26e220bb463540027f867b278a5fdcfe0178eb65246837f8e5d51ff2211366565817ef58c03ebe13a77674d77c603832102b02885b35fc461d38e4d29852d3354830ba5f0171fb0b75bbe5fa4c0a6fd6375515268cb7e51e885fe2208f636ce39458229084470ee7868bf98824ddb8b14da3b1cb45f64626f3ba9fea45fa4c1fea20d563732a144cc1147c6ec17a3d8f4bfea17a5589d8b099592f28b4ed8fbdf8b5bc89a80458e24ed0c34b4e942291cc91e693bc5f48805d74e60b82b7fb044c31b67fd62b6ba5ff42263756048a17d3334d38552f8d3c46cda340a581d8d0356f7450aed9f26027b3bead28830cf7f12e9e9d2a0845d5afddf427a11815bd0bf46cca63418267416330480164a61d3a58571a184bbb235536732a29617f4caad59b9352d77b62b6b7f8d0beca5b57c7f0d209bd2402674f6d700622f6d6608d743d8e0c1a426958c5bd07c069728b6c63c0c0b49809028500221a58a861d12a090f392395953502aedb1ff06a9f0d606ffd680818c5b9a0d57c6c2c0f056352b774385e199318dcbb4204060ff196b814386050f6433ecbe4f12fa08c5d63975dd9904fa58e1959020df7ec9ce6846b976d19266b3c941c53b2096e4631b24f9ff7438083adcd9b70fa1a3fad85e39340a80cbb7902b66aeba920c624055845bcb20ec199e364f401435f9b2c1c0b86bb0e0adf82bdfd80a629895c2598de22c4eb6d1145b3c458f6fd023f86adbefb0775f55711964d64163bc7bc39168838158f3125ef3163544eeaee67c701902d9a62b716c26048007bcc51360e866c03978e973c2a4170b3adea71ad637e24508d113ac7c4a06c48b53143615c863707c4420c647cc7b908f9a7705925f414fcee5d8279ce3cfb5cc622e791434947aa8f9c6209624746d205db9432d0b67d6a12c20db0db5193287937da0aa04878d7905b988a885d3db8bb205";
pub const RDATA_SECTION: &str = "28b52ffd00606d27004a4ae40e48c056556bf82e1353f1f6ad24cbdb0844999b8920fc7f04d1129ab2e85ae617256b72e94df6432c3a6ad6cd793a3bf79c5f267902a915e71d2b701eaa9305f4507f4a9219ae91dd29d300da00de00b1fff430a8fff1d9c964b17fc2115ee2154732f61379d7fb64b2d735df12f17f9a2f01b8afafded8a84ff58c68ac2cc79056e30b7f1735eb0ffa7ea690971f435edce86274f8005263b673b393fb577c8bc5aff2ad9b0fc0e451a847a0e311948fa0f52f39fe25c6b3483c8bc21bb8f0aa13af226376fcb08f21124a114af959bbb0fec5fa91cdcfe242fa17e957fd0256443e86c82ff38f4694a20439c1ec84c99118a1415712171199cda04dd186a1160a0a7d0097029551a29bb14c4e1ed8085283e8c4d15c32029a18e9318308c50e8002a61ccb2b3496492c201a60d6b289d6b2cad8b2a905c48d72ad225f60c013a0692da200aa3ae2625f6ea1bd6c7a01f01848832410ca934f2de1f129249f8221e353423e45e3277d6bd4945bf9445b99b492c28d66a64726b0f7a911ff29954711b53e929aad36d156ab8cab01dcd5a7550a8d3d78df264d7b62ffd0cb761cfb77bcec9a1188770044830d4180f966151e56e1abce3760e28b3de87b063e1daa03e2e11151abdd5ebb6b1984f87f7ac6a0a0a097d068de9257e27588c52b8e36f623d9c3e07834d474363c136a38190fac7673f1d46c215eba9c2dbd6b4910e5cd950cfccfde13e7e4917777f672d01e091e4fa7bcb912eae4d9aaed5d54b49537573a3d8a55c34d499d9d1a44962279c9f396e2e26a92ba5a923969ad9aa4ceac37fdeddc9a21e5c08fb751ac164887f3784bd3bae359dc3dabb53ddbad1946b56dbd678f67abbb53342dcfc756dccfd69e0792906be81fac70e07a17d0cb1471b28c8a3f49914359de5c96e3301accf5b0d6c3583005ff45454545288a80ea124db549a75a0535cd5636818f338d035c9d83b6bab40251d44cb589a65a45a7fa34aa3ea940196e34380213a0de00ccbbb47805a44112005cffd09d59cd2bccd0ccd09433d524efd9b333d7ee664ed2c44c6ace90a8f897f4d55db8cbededaaaf862bf85af68837bca4af9e3cdadfb39a27cf9225ce0ae14bfc583134c1b3563cc36a7b3fa4cfc9db85b32ecb31f409816a1a7ee11a4ad8b4f55ef224c36b64341a1c0e375d870f391b88bf3535abb985bf2959863f9ebd691d439ecf498615fddd70bc6918bee06db8237dc85d45d3d016869f9e41d0c1e990c3d9506def8a35c7f2d25bca8d5b774a37ded65b9239278fbc68ddf970c65a8ea708747e2841f99e35ad1667ebcf4fafa7dea4b7141a3f9ea489f34329068094a88150698831234322329282a48503c08299a251731200b2604044c819e6542049c2284819e54fda00e599094f6518b34ceea7b9150cbdfca790df2f4579855493ba37b39633853c63cf8ca262952c2754456690aa93c8160361e36d2e81ac7f99ae3f8868d720b1ff9770676380f52dc9e025e9cc01f6df90bf45f024e08f483e103681ae4b221dd11b1bfd4e8ef44dfe5cc93302f788a483b4647806378af1dc71d595fbec91dc195ff0c4f22eefc81693458f63cdde067b21aff152c735e0476437e7b04c3154f24ac5647aa9984c2f35c6c100fa68539b8071d901c83e9849d7ab68fbd9f2942d5dea958318d5a4a5e83ce29fca6f00a61dd9b4050a5690d663e405c9436f2fd040510f26fbe961f1f1dbe3124c90398ad36d3ff3eadfc967f38fef798c819e774d47e4b303";
pub const DATA_SECTION: &str = "28b52ffd00608d0100e0ffffffff0032a2df2d992b00cd5d20d266d4ff01000000020802010007004bb88a60e0cc28123daf068531380d24a005";
pub const PDATA_SECTION: &str = "28b52ffd0060ad0600128d272e606dd21a21348cef5e004d32aa41600732acd535d5aa0a9758a5aaf7ab892e09b8a1b94ce736420849d8acfa08526f73e572982bec63e3f26c5d1cc816c556e7f3d872d86af8341618997260701853da95c76771d531c579a00a2e337579ea7c9ca788a7800980c373124b9b25cbc0d2449adc44426e9fcfad62e2a6d0126e980fe1161d653e822386ab8e2c43255f194324439a2fcd10c4b1d9c28c051c280003718b011038c1f3feffff1b0a365c80eb10ffae68fb7b4dfa391996d8d67e741c37c7ee0e745da94ebfd12e1d92776a17";
pub const RELOC_SECTION: &str = "28b52ffd00607d010074020020000028000000d8a0e0a0e8a0f0a0f8a008a1c8a1e0a1e8a170a288a290a298a2a0a2a8a2000100b756c113";

pub fn decode_hex_zstd(input: &str) -> Vec<u8> {
    let compressed = hex::decode(input).expect("invalid hex");
    zstd::decode_all(Cursor::new(compressed)).expect("zstd decode failed")
}

fn create() -> PeBuilder<pe_builder::X64Dll> {
    let text_section = AddSectionArgs {
        name: SectionName::from_str(".text"),
        data: decode_hex_zstd(TEXT_SECTION),
        virtual_address: 0,
        virtual_size: 0,
        characteristics: SectionFlags::text(),
    };

    let rdata_section = AddSectionArgs {
        name: SectionName::from_str(".rdata"),
        data: decode_hex_zstd(RDATA_SECTION),
        virtual_address: 0,
        virtual_size: 0,
        characteristics: SectionFlags::rdata(),
    };

    let data_section = AddSectionArgs {
        name: SectionName::from_str(".data"),
        data: decode_hex_zstd(DATA_SECTION),
        virtual_address: 0,
        virtual_size: 0,
        characteristics: SectionFlags::data(),
    };

    let pdata_section = AddSectionArgs {
        name: SectionName::from_str(".pdata"),
        data: decode_hex_zstd(PDATA_SECTION),
        virtual_address: 0,
        virtual_size: 0,
        characteristics: SectionFlags::pdata(),
    };

    let reloc_section = AddSectionArgs {
        name: SectionName::from_str(".reloc"),
        data: decode_hex_zstd(RELOC_SECTION),
        virtual_address: 0,
        virtual_size: 0,
        characteristics: SectionFlags::reloc(),
    };

    let builder = DataDirectoryBuilder::new()
        .export(0x27F0, 0x4C)
        .import(0x283C, 0x50)
        .resource(0x0, 0x0)
        .exception(0x4000, 0x174)
        .security(0x0, 0x0)
        .base_reloc(0x5000, 0x28)
        .debug(0x22B0, 0x54)
        .architecture(0x0, 0x0)
        .global_ptr(0x0, 0x0)
        .tls(0x0, 0x0)
        .load_config(0x2170, 0x140)
        .bound_import(0x0, 0x0)
        .iat(0x2000, 0xD8)
        .delay_import(0x0, 0x0)
        .clr(0x0, 0x0)
        .reserved(0x0, 0x0);

    let dll_characteristics = DllCharacteristicsBuilder::new()
        .high_entropy_va()
        .dynamic_base()
        .nx_compat()
        .build();

    let file_characteristics = FileCharacteristicsBuilder::new()
        .executable_image()
        .large_address_aware()
        .dll()
        .build();

    let result: PeBuilder<_> = PeBuilder::x64_dll()
        .with_subsystem(Subsystem::WindowsGui as u16)
        .with_dll_characteristics(dll_characteristics)
        .with_characteristics(file_characteristics)
        .with_data_directories(builder.build())
        .section(text_section)
        .section(rdata_section)
        .section(data_section)
        .section(pdata_section)
        .section(reloc_section)
        .with_entry_point(0x1324);

    result
}

pub async fn create_and_load() {

    let current_exe = std::env::current_exe().unwrap();
    let current_dir = current_exe.parent().unwrap().to_owned();
    let file_path = current_dir.join("test.dll");

    let result = create()
        .build_and_save(&file_path).await;

    if let Err(err) = result {
        println!("Error whilst building: {}", err);
        return;
    }

    if !file_path.exists() {
        println!("Could not find file {}", file_path.display());
        return;
    }

    let mut file_path_bytes: Vec<u16> = file_path
        .as_os_str()
        .encode_wide()
        .collect();
    file_path_bytes.push(0);
    let file_path_ptr = file_path_bytes.as_ptr();

    let handle = unsafe {
        LoadLibraryExW(
            file_path_ptr,
            core::ptr::null_mut(),
            0
        )
    };

    if handle.is_null() {
        let err = unsafe { GetLastError() };
        println!("LoadLibraryExW failed. GetLastError = {}", err);
        return;
    }

    println!("LoadLibraryExW 0x{:X}", handle as usize);
}