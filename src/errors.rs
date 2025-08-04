use std::fmt::{self, Display};

#[derive(Debug)]
pub struct InvalidLanguageValue {
    pub invalid_value: std::collections::HashMap<String, String>,
    pub msg: String,
}
impl Display for InvalidLanguageValue {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { write!(f, "{}", self.msg) }
}
impl std::error::Error for InvalidLanguageValue {}

#[derive(Debug)]
pub struct DeprecatedLanguageValue {
    pub msg: String,
    pub id: String,
    pub name: String,
    pub reason: String,
    pub change_to: String,
    pub ret_remedy: String,
    pub effective: String,
}
impl Display for DeprecatedLanguageValue {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { write!(f, "{}", self.msg) }
}
impl std::error::Error for DeprecatedLanguageValue {}

#[derive(Debug)]
pub enum LangError {
    InvalidLanguage(InvalidLanguageValue),
    DeprecatedLanguage(DeprecatedLanguageValue)
}
impl std::error::Error for LangError {}
impl Display for LangError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            LangError::InvalidLanguage(e) => write!(f, "{}", e),
            LangError::DeprecatedLanguage(e) => write!(f, "{}", e)
        }
    }
}
