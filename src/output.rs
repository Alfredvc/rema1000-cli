use anyhow::{Context, Result};
use serde_json::Value;
use std::io::{self, IsTerminal, Write};

pub struct Output {
    pub json: bool,
    pub fields: Option<Vec<String>>,
}

impl Output {
    pub fn new(json: bool, fields: Option<String>) -> Self {
        Self {
            json,
            fields: fields.map(|f| f.split(',').map(|s| s.trim().to_string()).collect()),
        }
    }

    pub fn print_json(&self, value: &Value) -> Result<()> {
        let filtered = self.filter_fields(value.clone());
        let formatted = self.format_json(&filtered)?;
        println!("{}", formatted);
        Ok(())
    }

    pub fn print_error(&self, msg: &str) {
        let error_json = serde_json::json!({"error": msg});
        eprintln!("{}", serde_json::to_string(&error_json).unwrap());
    }

    pub fn write_binary(&self, data: &[u8], output_path: Option<&str>) -> Result<()> {
        match output_path {
            Some(path) => {
                std::fs::write(path, data).context("Failed to write file")?;
            }
            None => {
                if io::stdout().is_terminal() {
                    anyhow::bail!(
                        "Binary output detected on TTY. Use --output <file> or pipe to a file."
                    );
                }
                io::stdout()
                    .write_all(data)
                    .context("Failed to write to stdout")?;
            }
        }
        Ok(())
    }

    fn is_compact(&self) -> bool {
        self.json || !io::stdout().is_terminal()
    }

    fn format_json(&self, value: &Value) -> Result<String> {
        if self.is_compact() {
            serde_json::to_string(value).context("Failed to serialize JSON")
        } else {
            serde_json::to_string_pretty(value).context("Failed to serialize JSON")
        }
    }

    fn filter_fields(&self, value: Value) -> Value {
        let fields = match &self.fields {
            Some(f) => f,
            None => return value,
        };

        match value {
            Value::Object(map) => {
                let array_keys = ["value", "results", "items", "offers", "transactions"];
                let has_inner_array = map
                    .iter()
                    .any(|(k, v)| array_keys.contains(&k.as_str()) && v.is_array());

                if has_inner_array {
                    let filtered: serde_json::Map<String, Value> = map
                        .into_iter()
                        .map(|(k, v)| {
                            if v.is_array() && array_keys.contains(&k.as_str()) {
                                (k, self.filter_fields(v))
                            } else {
                                (k, v)
                            }
                        })
                        .collect();
                    Value::Object(filtered)
                } else {
                    let filtered: serde_json::Map<String, Value> = map
                        .into_iter()
                        .filter(|(k, _)| fields.iter().any(|f| f == k))
                        .collect();
                    Value::Object(filtered)
                }
            }
            Value::Array(arr) => {
                let filtered: Vec<Value> = arr
                    .into_iter()
                    .map(|item| self.filter_fields(item))
                    .collect();
                Value::Array(filtered)
            }
            other => other,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_filter_fields_object() {
        let output = Output::new(false, Some("id,name".to_string()));
        let value = json!({"id": 1, "name": "test", "extra": "removed"});
        let filtered = output.filter_fields(value);
        assert_eq!(filtered, json!({"id": 1, "name": "test"}));
    }

    #[test]
    fn test_filter_fields_array() {
        let output = Output::new(false, Some("id".to_string()));
        let value = json!([{"id": 1, "name": "a"}, {"id": 2, "name": "b"}]);
        let filtered = output.filter_fields(value);
        assert_eq!(filtered, json!([{"id": 1}, {"id": 2}]));
    }

    #[test]
    fn test_filter_fields_none() {
        let output = Output::new(false, None);
        let value = json!({"id": 1, "name": "test"});
        let filtered = output.filter_fields(value.clone());
        assert_eq!(filtered, value);
    }

    #[test]
    fn test_filter_fields_nested_envelope() {
        let output = Output::new(false, Some("id".to_string()));
        let value = json!({
            "metadata": {"version": "v1"},
            "value": [{"id": 1, "name": "a"}, {"id": 2, "name": "b"}]
        });
        let filtered = output.filter_fields(value);
        assert_eq!(
            filtered,
            json!({
                "metadata": {"version": "v1"},
                "value": [{"id": 1}, {"id": 2}]
            })
        );
    }

    #[test]
    fn test_format_json_compact() {
        let output = Output::new(true, None);
        let value = json!({"id": 1});
        let formatted = output.format_json(&value).unwrap();
        assert_eq!(formatted, "{\"id\":1}");
    }
}
