use std::io::Write;
use std::fs::{File, self};
use std::path::{Path};
use regex::Regex;

fn add_serde_derives(code: &str) -> String {
    let re = Regex::new(r"#\[derive\(([^)]*DdsType[^)]*)\)\]").unwrap();

    re.replace_all(code, |caps: &regex::Captures| {
        let existing = &caps[1];
        let mut items: Vec<&str> = existing.split(',').map(|s| s.trim()).collect();

        for extra in ["Clone", "serde::Serialize", "serde::Deserialize"] {
            if !items.iter().any(|i| *i == extra || i.ends_with(extra.rsplit("::").next().unwrap())) {
                items.push(extra);
            }
        }
        format!("#[derive({})]", items.join(", "))
    })
    .into_owned()
}

fn main() {
    let build_path = Path::new("src/models/idl");
    fs::create_dir_all(build_path).expect("Creating build path failed");
    let mut includes = String::new();
    includes.push_str("#![allow(non_snake_case, dead_code)]");

    let idl_folder_path = Path::new("idl");
    let mut idl_names: Vec<String> = Vec::new();
    for idl_file in fs::read_dir(idl_folder_path).expect("Cannot open idl_folder") {
        let entry = idl_file.expect("Cannot open .idl file");
        let fullname = entry.path();
        let fullname = fullname.file_stem().unwrap().to_str().unwrap();
        let idl_path = idl_folder_path.join(fullname.to_owned() + ".idl");
        let compiled_idl = dust_dds_gen::compile_idl(&idl_path).expect("Couldn't parse IDL file");
        let compiled_idl = add_serde_derives(&compiled_idl);
        let out_path = build_path.join(fullname.to_owned() + ".rs");
        let mut file = File::create(out_path).expect("Failed to create file");
        file.write_all(compiled_idl.as_bytes()).expect("Failed to write to file");
        includes.push_str(format!(r#"include!(concat!("models", "/idl/{}.rs"));"#, fullname).as_mut_str());

        idl_names.push(fullname.to_string());
    }

    let mut file = File::create("src/generated.rs").unwrap();
    includes.push_str("\npub mod topic_registry {\n");
    includes.push_str("    use dust_dds::domain::domain_participant::DomainParticipant;\n");
    includes.push_str("    use dust_dds::infrastructure::qos::{QosKind, TopicQos};\n");
    includes.push_str("    use dust_dds::listener::NO_LISTENER;\n");
    includes.push_str("    use dust_dds::infrastructure::status::NO_STATUS;\n\n");
    includes.push_str("    pub fn create_topic_by_idl(\n");
    includes.push_str("        participant: &DomainParticipant,\n");
    includes.push_str("        idl_filename: &str,\n");
    includes.push_str("        topic_name: &str,\n");
    includes.push_str("        topic_qos: TopicQos,\n");
    includes.push_str("    ) -> Result<(), String> {\n");
    includes.push_str("        match idl_filename {\n");
    for name in &idl_names {
        includes.push_str(&format!(
            "            \"{name}.idl\" => participant\n                .create_topic::<super::{name}::Message>(topic_name, \"{name}Type\", QosKind::Specific(topic_qos), NO_LISTENER, NO_STATUS)\n                .map(|_| ())\n                .map_err(|e| format!(\"create_topic failed for '{{topic_name}}': {{:?}}\", e)),\n",
            name = name
        ));
    }
    includes.push_str("            other => Err(format!(\"Unknown idlFileName in config: {other}\")),\n");
    includes.push_str("        }\n");
    includes.push_str("    }\n");
    includes.push_str("}\n");
    file.write_all(includes.as_bytes()).expect("Failed to write to file");
}
