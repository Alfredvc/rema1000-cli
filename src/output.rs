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

    pub fn print_json(&self, _value: &serde_json::Value) -> anyhow::Result<()> {
        todo!()
    }

    pub fn print_error(&self, _msg: &str) {
        todo!()
    }

    pub fn write_binary(&self, _data: &[u8], _output_path: Option<&str>) -> anyhow::Result<()> {
        todo!()
    }
}
