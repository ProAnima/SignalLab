//! A tool's arguments checked against the `inputSchema` it declares, before
//! the tool runs: a field it does not have, a value of the wrong type, a
//! required one missing, one outside its `enum`, `minimum` or `maximum` is
//! refused with the field named — never ignored, never replaced by a default.
//!
//! Only the part of JSON Schema the tools use is known here (`KNOWN`); a test
//! fails on a schema that uses another keyword, which would otherwise not be
//! checked at all.

use serde_json::{Map, Value};
use signal_lab_engine::error::EngineError;

/// The keywords this checker applies (`title` and `description` only describe).
#[cfg(test)]
const KNOWN: [&str; 10] = ["type", "properties", "required", "additionalProperties", "enum", "minimum", "maximum", "items", "title", "description"];

/// `value` against `schema`; the first thing wrong, with the field's path (`auth.scheme`, `args[2]`).
pub(crate) fn check(schema: &Value, value: &Value) -> Result<(), EngineError> {
    at(schema, value, "")
}

fn named(path: &str, key: &str) -> String {
    if path.is_empty() {
        key.to_string()
    } else {
        format!("{path}.{key}")
    }
}

/// The name a refusal gives the field: the path, or "arguments" for the whole.
fn shown(path: &str) -> &str {
    if path.is_empty() {
        "arguments"
    } else {
        path
    }
}

fn is_type(value: &Value, kind: &str) -> bool {
    match kind {
        "object" => value.is_object(),
        "array" => value.is_array(),
        "string" => value.is_string(),
        "boolean" => value.is_boolean(),
        // Written as a whole number: 5.0 is a float to the tools, which read whole numbers only.
        "integer" => value.is_i64() || value.is_u64(),
        "number" => value.is_number(),
        "null" => value.is_null(),
        _ => false,
    }
}

fn at(schema: &Value, value: &Value, path: &str) -> Result<(), EngineError> {
    let Some(schema) = schema.as_object() else { return Ok(()) };
    if let Some(kind) = schema.get("type") {
        let kinds: Vec<&str> = match kind {
            Value::String(kind) => vec![kind.as_str()],
            Value::Array(kinds) => kinds.iter().filter_map(Value::as_str).collect(),
            _ => Vec::new(),
        };
        if !kinds.is_empty() && !kinds.iter().any(|kind| is_type(value, kind)) {
            return Err(EngineError::new("mcp.argument_type").with("name", shown(path)).with("expected", kinds.join(" | ")));
        }
    }
    if let Some(allowed) = schema.get("enum").and_then(Value::as_array) {
        if !allowed.contains(value) {
            let values: Vec<String> = allowed.iter().map(Value::to_string).collect();
            return Err(EngineError::new("mcp.argument_enum").with("name", shown(path)).with("values", values.join(", ")));
        }
    }
    if let Some(number) = value.as_f64() {
        if let Some(min) = schema.get("minimum").filter(|min| min.as_f64().is_some_and(|min| number < min)) {
            return Err(EngineError::new("mcp.argument_below").with("name", shown(path)).with("min", min.to_string()));
        }
        if let Some(max) = schema.get("maximum").filter(|max| max.as_f64().is_some_and(|max| number > max)) {
            return Err(EngineError::new("mcp.argument_above").with("name", shown(path)).with("max", max.to_string()));
        }
    }
    if let Some(object) = value.as_object() {
        fields(schema, object, path)?;
    }
    if let (Some(items), Some(list)) = (schema.get("items"), value.as_array()) {
        for (index, item) in list.iter().enumerate() {
            at(items, item, &format!("{}[{index}]", shown(path)))?;
        }
    }
    Ok(())
}

fn fields(schema: &Map<String, Value>, object: &Map<String, Value>, path: &str) -> Result<(), EngineError> {
    let empty = Map::new();
    let properties = schema.get("properties").and_then(Value::as_object).unwrap_or(&empty);
    for required in schema.get("required").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str) {
        if object.get(required).is_none_or(Value::is_null) {
            return Err(EngineError::new("mcp.argument_missing").with("name", named(path, required)));
        }
    }
    for (key, item) in object {
        match (properties.get(key), schema.get("additionalProperties")) {
            (Some(property), _) => {
                // null stands for "not given", as the tools read it.
                if !item.is_null() {
                    at(property, item, &named(path, key))?;
                }
            }
            (None, Some(Value::Bool(false))) => return Err(EngineError::new("mcp.argument_unknown").with("name", named(path, key))),
            (None, Some(extra @ Value::Object(_))) => at(extra, item, &named(path, key))?,
            (None, _) => {}
        }
    }
    Ok(())
}

/// Every keyword a schema uses, at any depth, that this checker does not apply.
#[cfg(test)]
pub(crate) fn unknown_keywords(schema: &Value) -> Vec<String> {
    let mut found = Vec::new();
    let Some(object) = schema.as_object() else { return found };
    for (key, value) in object {
        if !KNOWN.contains(&key.as_str()) {
            found.push(key.clone());
        }
        match key.as_str() {
            "properties" => {
                for property in value.as_object().into_iter().flat_map(|properties| properties.values()) {
                    found.extend(unknown_keywords(property));
                }
            }
            "items" | "additionalProperties" => found.extend(unknown_keywords(value)),
            _ => {}
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn code(schema: &Value, value: Value) -> Option<(String, String)> {
        check(schema, &value).err().map(|error| (error.code.clone(), error.params.get("name").cloned().unwrap_or_default()))
    }

    #[test]
    fn what_a_schema_says_is_held() {
        let schema = json!({
            "type": "object",
            "properties": {
                "url": { "type": "string" },
                "qos": { "type": "integer", "enum": [0, 1, 2] },
                "seconds": { "type": "number", "minimum": 0.1, "maximum": 60 },
                "headers": { "type": "object", "additionalProperties": { "type": "string" } },
                "params": { "type": "object", "additionalProperties": { "type": ["string", "number", "boolean"] } },
                "protocols": { "type": "array", "items": { "type": "string" } },
                "auth": { "type": "object", "properties": { "scheme": { "type": "string" } }, "required": ["scheme"], "additionalProperties": false },
                "document": { "type": "object" },
            },
            "required": ["url"],
            "additionalProperties": false,
        });
        assert_eq!(code(&schema, json!({ "url": "x" })), None);
        assert_eq!(code(&schema, json!({ "url": "x", "qos": null, "document": { "anything": [1] } })), None, "null is not given; a free object is free");
        assert_eq!(code(&schema, json!({})), Some(("mcp.argument_missing".into(), "url".into())));
        assert_eq!(code(&schema, json!({ "url": null })), Some(("mcp.argument_missing".into(), "url".into())));
        assert_eq!(code(&schema, json!({ "url": "x", "verb": "GET" })), Some(("mcp.argument_unknown".into(), "verb".into())));
        assert_eq!(code(&schema, json!({ "url": 5 })), Some(("mcp.argument_type".into(), "url".into())));
        assert_eq!(code(&schema, json!({ "url": "x", "qos": 3 })), Some(("mcp.argument_enum".into(), "qos".into())));
        assert_eq!(code(&schema, json!({ "url": "x", "qos": 1.0 })), Some(("mcp.argument_type".into(), "qos".into())), "a whole number written as a float");
        assert_eq!(code(&schema, json!({ "url": "x", "seconds": 0.05 })), Some(("mcp.argument_below".into(), "seconds".into())));
        assert_eq!(code(&schema, json!({ "url": "x", "seconds": 61 })), Some(("mcp.argument_above".into(), "seconds".into())));
        assert_eq!(code(&schema, json!({ "url": "x", "headers": { "Accept": 1 } })), Some(("mcp.argument_type".into(), "headers.Accept".into())));
        assert_eq!(code(&schema, json!({ "url": "x", "params": { "n": 1, "on": true, "s": "x" } })), None);
        assert_eq!(code(&schema, json!({ "url": "x", "params": { "n": [1] } })), Some(("mcp.argument_type".into(), "params.n".into())));
        assert_eq!(code(&schema, json!({ "url": "x", "protocols": ["a", 2] })), Some(("mcp.argument_type".into(), "protocols[1]".into())));
        assert_eq!(code(&schema, json!({ "url": "x", "auth": { "token": "t" } })), Some(("mcp.argument_missing".into(), "auth.scheme".into())));
        assert_eq!(code(&schema, json!({ "url": "x", "auth": { "scheme": "basic", "realm": "r" } })), Some(("mcp.argument_unknown".into(), "auth.realm".into())));
        assert_eq!(code(&schema, json!("x")), Some(("mcp.argument_type".into(), "arguments".into())));
        let refused = check(&schema, &json!({ "url": "x", "params": { "n": [1] } })).unwrap_err();
        assert_eq!(refused.params["expected"], "string | number | boolean");
    }

    #[test]
    fn a_keyword_this_checker_does_not_apply_is_found() {
        assert!(unknown_keywords(&json!({ "type": "object", "properties": { "a": { "type": "string", "description": "x" } } })).is_empty());
        assert_eq!(unknown_keywords(&json!({ "type": "object", "properties": { "a": { "type": "string", "pattern": "^x" } } })), vec!["pattern"]);
        assert_eq!(unknown_keywords(&json!({ "type": "array", "items": { "oneOf": [] } })), vec!["oneOf"]);
    }
}
