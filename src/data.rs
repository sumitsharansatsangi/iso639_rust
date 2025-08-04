use once_cell::sync::Lazy;
use std::collections::HashMap;
use std::fs;

// Strong types for clarity
pub static MAPPING_DATA: Lazy<HashMap<String, HashMap<String, HashMap<String, String>>>> = Lazy::new(|| {
    let s = fs::read_to_string("data/iso-639.json").expect("Missing iso-639.json");
    serde_json::from_str(&s).expect("Corrupt iso-639.json")
});
pub static MAPPING_SCOPE: Lazy<HashMap<String, String>> = Lazy::new(|| {
    let s = fs::read_to_string("data/iso-639_scope.json").expect("Missing iso-639_scope.json");
    serde_json::from_str(&s).expect("Corrupt iso-639_scope.json")
});
pub static MAPPING_TYPE: Lazy<HashMap<String, String>> = Lazy::new(|| {
    let s = fs::read_to_string("data/iso-639_type.json").expect("Missing iso-639_type.json");
    serde_json::from_str(&s).expect("Corrupt iso-639_type.json")
});
pub static MAPPING_DEPRECATED: Lazy<HashMap<String, HashMap<String, serde_json::Value>>> = Lazy::new(|| {
    let s = fs::read_to_string("data/iso-639_deprecated.json").expect("Missing iso-639_deprecated.json");
    serde_json::from_str(&s).expect("Corrupt iso-639_deprecated.json")
});
pub static MAPPING_MACRO: Lazy<serde_json::Value> = Lazy::new(|| {
    let s = fs::read_to_string("data/iso-639_macro.json").expect("Missing iso-639_macro.json");
    serde_json::from_str(&s).expect("Corrupt iso-639_macro.json")
});
pub static MAPPING_REF_NAME: Lazy<HashMap<String, String>> = Lazy::new(|| {
    let s = fs::read_to_string("data/iso-639_ref_name.json").expect("Missing iso-639_ref_name.json");
    serde_json::from_str(&s).expect("Corrupt iso-639_ref_name.json")
});
pub static MAPPING_OTHER_NAMES: Lazy<HashMap<String, Vec<String>>> = Lazy::new(|| {
    let s = fs::read_to_string("data/iso-639_other_names.json").expect("Missing iso-639_other_names.json");
    serde_json::from_str(&s).expect("Corrupt iso-639_other_names.json")
});
pub static LANG_NAMES: Lazy<Vec<String>> = Lazy::new(|| {
    let s = fs::read_to_string("data/iso-639_langs.json").expect("Missing iso-639_langs.json");
    serde_json::from_str(&s).expect("Corrupt iso-639_langs.json")
});
