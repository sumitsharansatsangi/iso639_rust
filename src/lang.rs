use crate::data::*;
use crate::errors::{DeprecatedLanguageValue, InvalidLanguageValue, LangError};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lang {
    pub name: String,
    pub pt1: String,
    pub pt2b: String,
    pub pt2t: String,
    pub pt3: String,
    pub pt5: String,
}

static ABRS: phf::Map<&'static str, &'static str> = phf::phf_map! {
    "A" => "Ancient", "C" => "Constructed", "E" => "Extinct", "H" => "Historical",
    "I" => "Individual", "L" => "Living", "M" => "Macrolanguage", "S" => "Special"
};

impl Lang {
    /// Main constructor (use just one main argument, or by tag)
    pub fn new(
        name_or_identifier: Option<&str>,
        name: Option<&str>,
        pt1: Option<&str>,
        pt2b: Option<&str>,
        pt2t: Option<&str>,
        pt3: Option<&str>,
        pt5: Option<&str>,
    ) -> Result<Self, LangError> {
        // 1. Try by any tag in order
        let mut found: Option<HashMap<String, String>> = None;

        let try_tags = vec![
            ("name", name),
            ("pt1", pt1),
            ("pt2b", pt2b),
            ("pt2t", pt2t),
            ("pt3", pt3),
            ("pt5", pt5),
        ];
        for (tag, opt_val) in try_tags {
            if let Some(val) = opt_val {
                found = MAPPING_DATA.get(tag).and_then(|m| m.get(val)).cloned();
                if found.is_some() {
                    break;
                }
            }
        }
        // Fallback: try main argument as any tag, then alternate names
        if found.is_none() {
            if let Some(arg) = name_or_identifier {
                for tag in &["pt1", "pt2b", "pt2t", "pt3", "pt5", "name"] {
                    found = MAPPING_DATA.get(*tag).and_then(|m| m.get(arg)).cloned();
                    if found.is_some() {
                        break;
                    }
                }
                if found.is_none() {
                    // Try alternate/printed names
                    found = MAPPING_REF_NAME.get(arg).and_then(|ref_name| {
                        MAPPING_DATA
                            .get("name")
                            .and_then(|m| m.get(ref_name))
                            .cloned()
                    });
                }
            }
        }
        // Check for deprecation file if not found
        if found.is_none() {
            // Only example for id, can add name/other lookup as needed
            let mut dep_info = None;
            if let Some(arg) = name_or_identifier {
                dep_info = MAPPING_DEPRECATED.get("id").and_then(|m| m.get(arg));
            }
            if let Some(dep_json) = dep_info {
                let id = dep_json
                    .get("id")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                let name = dep_json
                    .get("name")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                let reason = dep_json
                    .get("reason")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                let change_to = dep_json
                    .get("change_to")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                let ret_remedy = dep_json
                    .get("ret_remedy")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                let effective = dep_json
                    .get("effective")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();

                let reasons = phf::phf_map! {
                    "C" => "change", "D" => "duplicate", "N" => "non-existent",
                    "S" => "split", "M" => "merge", "Add" => "newly added",
                    "Dep" => "deprecated", "CC" => "code change",
                    "NC" => "name change", "NA" => "variant name(s) added",
                };
                let reason_str = reasons.get(reason.as_str()).unwrap_or(&"unknown reason");
                let remedy = if !change_to.is_empty() {
                    format!("Use [{}] instead.", change_to)
                } else if !ret_remedy.is_empty() {
                    if ret_remedy.ends_with('.') {
                        ret_remedy.clone() // Clone here
                    } else {
                        format!("{}.", ret_remedy)
                    }
                } else {
                    String::new()
                };

                let msg = format!(
                    "As of {}, [{}] for {} is deprecated due to {}. {}",
                    effective, id, name, reason_str, remedy
                );
                return Err(LangError::DeprecatedLanguage(DeprecatedLanguageValue {
                    msg,
                    id,
                    name,
                    reason,
                    change_to,
                    ret_remedy,
                    effective,
                }));
            }
            // No entry found
            let mut map = HashMap::new();
            if let Some(arg) = name_or_identifier {
                map.insert("name_or_identifier".to_string(), arg.to_string());
            }
            if let Some(x) = name {
                map.insert("name".to_string(), x.to_string());
            }
            if let Some(x) = pt1 {
                map.insert("pt1".to_string(), x.to_string());
            }
            if let Some(x) = pt2b {
                map.insert("pt2b".to_string(), x.to_string());
            }
            if let Some(x) = pt2t {
                map.insert("pt2t".to_string(), x.to_string());
            }
            if let Some(x) = pt3 {
                map.insert("pt3".to_string(), x.to_string());
            }
            if let Some(x) = pt5 {
                map.insert("pt5".to_string(), x.to_string());
            }
            return Err(LangError::InvalidLanguage(InvalidLanguageValue {
                invalid_value: map,
                msg: "No matching code found".to_string(),
            }));
        }

        // If found, construct Lang
        let d = found.unwrap();
        Ok(Lang {
            name: d.get("name").cloned().unwrap_or_default(),
            pt1: d.get("pt1").cloned().unwrap_or_default(),
            pt2b: d.get("pt2b").cloned().unwrap_or_default(),
            pt2t: d.get("pt2t").cloned().unwrap_or_default(),
            pt3: d.get("pt3").cloned().unwrap_or_default(),
            pt5: d.get("pt5").cloned().unwrap_or_default(),
        })
    }

    pub fn as_dict(&self) -> HashMap<&'static str, String> {
        [
            ("name", self.name.clone()),
            ("pt1", self.pt1.clone()),
            ("pt2b", self.pt2b.clone()),
            ("pt2t", self.pt2t.clone()),
            ("pt3", self.pt3.clone()),
            ("pt5", self.pt5.clone()),
        ]
        .iter()
        .cloned()
        .collect()
    }

    pub fn scope(&self) -> Option<&'static str> {
        let abbr = MAPPING_SCOPE.get(&self.pt3)?;
        ABRS.get(abbr.as_str()).copied()
    }
    pub fn lang_type(&self) -> Option<&'static str> {
        let abbr = MAPPING_TYPE.get(&self.pt3)?;
        ABRS.get(abbr.as_str()).copied()
    }
    pub fn macro_lang(&self) -> Option<Self> {
        let v = MAPPING_MACRO.get("individual")?.get(&self.pt3)?;
        if let Some(macro_pt3) = v.as_str() {
            Lang::new(Some(macro_pt3), None, None, None, None, None, None).ok()
        } else {
            None
        }
    }
    pub fn individuals(&self) -> Vec<Lang> {
        MAPPING_MACRO
            .get("macro")
            .and_then(|m| m.get(&self.pt3))
            .and_then(|vals| vals.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|v| v.as_str())
                    .filter_map(|code| {
                        Lang::new(Some(code), None, None, None, None, None, None).ok()
                    })
                    .collect()
            })
            .unwrap_or_else(Vec::new)
    }

    pub fn other_names(&self) -> Vec<String> {
        MAPPING_OTHER_NAMES
            .get(&self.name)
            .cloned()
            .unwrap_or_else(Vec::new)
    }
}
