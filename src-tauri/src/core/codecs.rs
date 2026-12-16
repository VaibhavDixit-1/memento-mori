use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
pub struct MarkdownRecord { pub fields: BTreeMap<String, Value>, pub body: String, original_fields: BTreeMap<String, Value>, original_yaml: String }

impl MarkdownRecord {
    pub fn new(fields: BTreeMap<String, Value>, body: String) -> Self {
        Self { original_fields: BTreeMap::new(), original_yaml: String::new(), fields, body }
    }
}

pub fn parse_markdown(input: &str) -> Result<MarkdownRecord, String> {
    let input = input.strip_prefix('\u{feff}').unwrap_or(input);
    if !input.starts_with("---\n") && !input.starts_with("---\r\n") { return Err("missing YAML frontmatter".into()); }
    let after = &input[4..];
    let end = after.find("\n---").ok_or("unterminated YAML frontmatter")?;
    let yaml = &after[..end];
    let fields: BTreeMap<String, Value> = serde_yaml::from_str(yaml).map_err(|e| e.to_string())?;
    let tail = &after[end + 4..];
    let body = tail.strip_prefix('\n').unwrap_or(tail).to_string();
    Ok(MarkdownRecord { original_fields: fields.clone(), original_yaml: yaml.to_string(), fields, body })
}

pub fn serialize_markdown(record: &MarkdownRecord) -> Result<String, String> {
    let yaml = if record.fields == record.original_fields { record.original_yaml.clone() } else { preserve_yaml_fields(record)? };
    Ok(format!("---\n{}\n---\n{}", yaml.trim_end_matches('\n'), record.body))
}

fn preserve_yaml_fields(record: &MarkdownRecord) -> Result<String, String> {
    let mut blocks: Vec<(Option<String>, String)> = Vec::new();
    let mut current_key: Option<String> = None;
    let mut current = String::new();
    for line in record.original_yaml.split_inclusive('\n') {
        let is_top_key = !line.chars().next().is_some_and(char::is_whitespace) && !line.trim_start().starts_with('#') && line.find(':').is_some();
        if is_top_key {
            if !current.is_empty() { blocks.push((current_key.take(), std::mem::take(&mut current))); }
            current_key = line.split_once(':').map(|(key, _)| key.trim().to_string());
        }
        current.push_str(line);
    }
    if !current.is_empty() { blocks.push((current_key, current)); }
    let mut emitted = std::collections::BTreeSet::new();
    let mut output = String::new();
    for (key, raw) in blocks {
        let Some(key) = key else { output.push_str(&raw); continue; };
        emitted.insert(key.clone());
        match (record.original_fields.get(&key), record.fields.get(&key)) {
            (Some(before), Some(after)) if before == after => output.push_str(&raw),
            (Some(_), Some(after)) => {
                output.push_str(&yaml_field(&key, after)?);
            }
            (Some(_), None) => {}
            (None, _) => output.push_str(&raw),
        }
    }
    let mut additions = BTreeMap::new();
    for (key, value) in &record.fields { if !emitted.contains(key) { additions.insert(key.clone(), value.clone()); } }
    for (key, value) in additions { output.push_str(&yaml_field(&key, &value)?); }
    Ok(output)
}

fn yaml_field(key: &str, value: &Value) -> Result<String, String> {
    fn scalar(value: &Value) -> Result<String, String> {
        Ok(match value {
            Value::String(text) => serde_json::to_string(text).map_err(|e| e.to_string())?,
            Value::Null => "null".into(), Value::Bool(v) => v.to_string(), Value::Number(v) => v.to_string(),
            Value::Array(items) => format!("[{}]", items.iter().map(scalar).collect::<Result<Vec<_>,_>>()?.join(", ")),
            Value::Object(map) => format!("{{{}}}", map.iter().map(|(key,value)| Ok(format!("{}: {}",key,scalar(value)?))).collect::<Result<Vec<_>,String>>()?.join(", ")),
        })
    }
    fn entry(key: &str, value: &Value, indent: usize, output: &mut String) -> Result<(), String> {
        let pad = " ".repeat(indent);
        if let Value::Object(map) = value {
            output.push_str(&format!("{}{}:\n", pad, key));
            for (child, value) in map { entry(child, value, indent + 2, output)?; }
        } else { output.push_str(&format!("{}{}: {}\n", pad, key, scalar(value)?)); }
        Ok(())
    }
    let mut output=String::new(); entry(key,value,0,&mut output)?; Ok(output)
}

pub fn parse_jsonl(input: &str) -> Result<Vec<Value>, String> {
    input.lines().filter(|line| !line.trim().is_empty()).map(|line| serde_json::from_str(line).map_err(|e| e.to_string())).collect()
}
pub fn serialize_jsonl(records: &[Value]) -> Result<String, String> {
    records.iter().map(serde_json::to_string).collect::<Result<Vec<_>, _>>().map(|lines| if lines.is_empty() { String::new() } else { format!("{}\n", lines.join("\n")) }).map_err(|e| e.to_string())
}
pub fn is_conflict_name(name: &str) -> bool { name.contains(".sync-conflict-") }
pub fn short_id() -> String { uuid::Uuid::new_v4().simple().to_string()[..8].to_string() }

#[cfg(test)] mod tests {
    use super::*;
    #[test] fn markdown_preserves_unknown_fields_and_body() {
        let source = "---\nid: \"a1\"\ntitle: \"A title\"\ncustom: [one, two]\n---\nBody\n";
        let parsed = parse_markdown(source).unwrap();
        assert_eq!(parsed.fields["custom"], serde_json::json!(["one", "two"]));
        assert_eq!(parsed.body, "Body\n");
        let serialized = serialize_markdown(&parsed).unwrap();
        let reparsed = parse_markdown(&serialized).unwrap();
        assert_eq!(reparsed.fields, parsed.fields);
        assert_eq!(reparsed.body, parsed.body);
        assert!(serialized.contains("id: \"a1\""));
        assert!(serialized.contains("custom: [one, two]"));
        let mut edited = parsed.clone();
        edited.fields.insert("title".into(), serde_json::json!("Changed"));
        let edited = serialize_markdown(&edited).unwrap();
        assert!(edited.contains("custom: [one, two]"));
        assert!(edited.contains("title: Changed") || edited.contains("title: \"Changed\""));
    }
    #[test] fn malformed_markdown_errors() { assert!(parse_markdown("plain text").is_err()); }
    #[test] fn jsonl_keeps_extra_keys() {
        let records = parse_jsonl("{\"id\":\"x\",\"future\":{\"v\":2}}\n").unwrap();
        assert_eq!(parse_jsonl(&serialize_jsonl(&records).unwrap()).unwrap(), records);
    }
    #[test] fn malformed_jsonl_errors() { assert!(parse_jsonl("{broken json}\n").is_err()); }
    #[test] fn date_and_new_strings_are_quoted() {
        let source="---\nid: \"id1\"\ncustom: keep\n---\n";
        let mut record=parse_markdown(source).unwrap();
        record.fields.insert("due".into(), serde_json::json!("2026-12-04"));
        record.fields.insert("title".into(), serde_json::json!("New title"));
        let result=serialize_markdown(&record).unwrap();
        assert!(result.contains("due: \"2026-12-04\""));
        assert!(result.contains("title: \"New title\""));
        assert!(result.contains("custom: keep"));
    }
    #[test] fn status_map_comments_unknown_fields_and_body_survive_metadata_edit() {
        let source = "---\n# locally added note\nid: \"t1\"\ntitle: \"Plan\"\nstatus:\n  open: \"2026-12-15T09:00:00+05:30\" # opened\n  done: \"2026-12-15T10:00:00+05:30\"\nfuture:\n  nested: [one, two]\n---\nBody line\n- [ ] Keep this checklist\n";
        let mut record = parse_markdown(source).unwrap();
        record.fields.insert("title".into(), serde_json::json!("Revised plan"));
        let serialized = serialize_markdown(&record).unwrap();
        assert!(serialized.contains("# locally added note"));
        assert!(serialized.contains("# opened"));
        assert!(serialized.contains("future:\n  nested: [one, two]"));
        assert!(serialized.ends_with("Body line\n- [ ] Keep this checklist\n"));
        let reparsed = parse_markdown(&serialized).unwrap();
        assert_eq!(reparsed.fields["status"]["done"], "2026-12-15T10:00:00+05:30");
        assert_eq!(reparsed.body, record.body);
    }
    #[test] fn conflict_names() { assert!(is_conflict_name("task.sync-conflict-20260101.md")); assert!(!is_conflict_name("task.md")); }
}
