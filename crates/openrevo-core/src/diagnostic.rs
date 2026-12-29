//! Стабильный код и параметры для клиентов. Русский текст остаётся в журнале,
//! CLI и интерфейсе, если перевод недоступен.
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Diagnostic {
    pub code: String,
    pub message: String,
    #[serde(default)]
    pub args: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context: Option<String>,
}

impl Diagnostic {
    pub fn new(code: &str, message: impl Into<String>, args: Vec<String>) -> Self {
        Self { code: code.into(), message: message.into(), args, context: None }
    }

    pub fn plain(message: impl Into<String>) -> Self {
        Self::new("", message, vec![])
    }
}

impl std::fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}
