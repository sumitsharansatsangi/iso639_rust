use crate::{lang::Lang, data::LANG_NAMES};

/// Check if a value is a valid language code or name
pub fn is_language(value: &str, tags: Option<&[&str]>) -> bool {
    use crate::data::{MAPPING_DATA, MAPPING_REF_NAME};
    let tags: Vec<&str> = tags.map(|x| x.to_vec()).unwrap_or_else(|| vec!["pt1","pt2b","pt2t","pt3","pt5","name","other_name"]);
    for tag in &tags {
        if *tag == "other_name" {
            if MAPPING_REF_NAME.contains_key(value) {
                return true;
            }
        } else if let Some(map) = MAPPING_DATA.get(*tag) {
            if map.contains_key(value) {
                return true;
            }
        }
    }
    false
}

/// Iterate through all valid `Lang`s sorted by name
pub fn iter_langs() -> impl Iterator<Item = Lang> {
    LANG_NAMES.iter()
        .filter_map(|name| Lang::new(Some(name), None, None, None, None, None, None).ok())
}
