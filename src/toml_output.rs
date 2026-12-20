//! Render one command reply with the runtime's TOML writer. Streaming
//! and MCP retain their framing and never enter this adapter.

use serde_json::{Value, json};

use crate::run::Writers;

pub(crate) fn render(to: &mut Writers<'_>, answer: impl FnOnce(&mut Writers<'_>) -> i32) -> i32 {
    let (mut output, mut error) = (Vec::new(), Vec::new());
    let exit = answer(&mut Writers {
        output: &mut output,
        error: &mut error,
        input: to.input,
        stop: to.stop,
    });
    for (bytes, field) in [(error, "refused"), (output, "result")] {
        if bytes.is_empty() {
            continue;
        }
        match document(&bytes, field) {
            Ok(text) => {
                let writer = if field == "refused" {
                    &mut *to.error
                } else {
                    &mut *to.output
                };
                if writer.write_all(text.as_bytes()).is_err() {
                    return 1;
                }
            }
            Err(reason) => {
                crate::say(to.error, &reason);
                return 1;
            }
        }
    }
    exit
}

fn document(bytes: &[u8], field: &str) -> Result<String, String> {
    let mut value = serde_json::from_slice(bytes)
        .unwrap_or_else(|_| Value::String(String::from_utf8_lossy(bytes).trim_end().to_owned()));
    if !value.is_object() {
        value = json!({ (field): value });
    }
    prepare(&mut value)?;
    operate::document::write(&value.to_string()).map_err(|why| why.to_string())
}

// Omit missing optional fields. Preserve positions in lists and never
// round a large unsigned counter to a floating point number.
fn prepare(value: &mut Value) -> Result<(), String> {
    match value {
        Value::Object(fields) => {
            fields.retain(|_, v| !v.is_null());
            for item in fields.values_mut() {
                prepare(item)?;
            }
        }
        Value::Array(items) => {
            for item in items {
                prepare(item)?;
            }
        }
        Value::Null => return Err("TOML cannot represent a missing list item.".into()),
        Value::Number(n) if n.is_u64() && !n.is_i64() => *value = Value::String(n.to_string()),
        _ => {}
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_single_answer_preserves_nested_values_and_large_counters() {
        let text = document(
            br#"{"rows":[{"name":"a","value":18446744073709551615,"absent":null}]}"#,
            "result",
        )
        .expect("TOML");
        let read = operate::document::read(&text).expect("readable TOML");
        let value: Value = serde_json::from_str(&read).expect("document");
        assert_eq!(
            value,
            json!({"rows":[{"name":"a","value":"18446744073709551615"}]})
        );
    }

    #[test]
    fn plain_refusals_are_quoted_as_toml() {
        let text = document(b"unavailable\n", "refused").expect("TOML");
        assert_eq!(text.trim(), r#"refused = "unavailable""#);
    }
}
