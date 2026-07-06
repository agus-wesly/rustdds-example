use std::io::Write;
use std::fs::{File, self};
use std::path::{Path};

fn main() {
    let build_path = Path::new("src/models/idl");
    fs::create_dir_all(build_path).expect("Creating build path failed");
    let mut includes = String::new();

    let idl_folder_path = Path::new("idl");
    for idl_file in fs::read_dir(idl_folder_path).expect("Cannot open idl_folder") {
        let entry = idl_file.expect("Cannot open .idl file");
        let fullname = entry.path();
        let fullname = fullname.file_stem().unwrap().to_str().unwrap();
        let idl_path = idl_folder_path.join(fullname.to_owned() + ".idl");
        let compiled_idl = dust_dds_gen::compile_idl(&idl_path).expect("Couldn't parse IDL file");
        let out_path = build_path.join(fullname.to_owned() + ".rs");
        let mut file = File::create(out_path).expect("Failed to create file");
        file.write_all(compiled_idl.as_bytes()).expect("Failed to write to file");
        includes.push_str(format!(r#"include!(concat!("models", "/idl/{}.rs"));"#, fullname).as_mut_str());
    }

    let mut file = File::create("src/generated.rs").unwrap();
    file.write_all(includes.as_bytes()).expect("Failed to write to file");
}
