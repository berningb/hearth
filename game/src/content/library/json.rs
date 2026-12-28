use serde_json::Value;
type Fields = Vec<(String, String)>;

fn label(key: &str) -> String {
    match key {
        "ride" => "Horse riding",
        "wear_armor" => "Wear armor",
        "wear_outfit" => "Wear outfits",
        "hold_item" => "Hold items",
        "sight_multiplier" => "Sight range",
        "armor_scale" => "Armor scale",
        "staticReason" => "Static pose",
        "variantOf" => "Based on",
        "sha256" => "SHA-256",
        "key" => "Asset ID",
        "kind" => "Catalog type",
        "file" => "Model file",
        "name" => "Original name",
        _ => {
            return key
                .replace('_', " ")
                .chars()
                .enumerate()
                .map(|(i, c)| if i == 0 { c.to_ascii_uppercase() } else { c })
                .collect();
        }
    }
    .into()
}
fn field(out: &mut Fields, key: &str, v: &Value) {
    let value = match v {
        Value::Bool(b) => if *b { "Yes" } else { "No" }.into(),
        Value::Number(n) if matches!(key, "armor_scale" | "sight_multiplier") => {
            format!("{}×", (n.as_f64().unwrap() * 1000.).round() / 1000.)
        }
        Value::Number(n) => n.to_string(),
        Value::String(s) => s.clone(),
        Value::Array(a) if a.iter().all(Value::is_string) => a
            .iter()
            .filter_map(Value::as_str)
            .collect::<Vec<_>>()
            .join(", "),
        Value::Object(m) => {
            for (k, v) in m {
                field(out, k, v)
            }
            return;
        }
        Value::Array(a) => {
            for (i, v) in a.iter().enumerate() {
                field(out, &format!("{key} {}", i + 1), v)
            }
            return;
        }
        Value::Null => return,
    };
    if !value.is_empty() {
        out.push((label(key), value))
    }
}
fn wrap_field(value: &str, width: f32, size: f32) -> Vec<String> {
    let mut result = vec![];
    for mut rest in value.lines() {
        while !rest.is_empty() {
            let mut used = 0.;
            let mut split = 0;
            let mut end = rest.len();
            for (i, c) in rest.char_indices() {
                used += size
                    * match c {
                        ' ' | '.' | ',' | 'i' | 'l' | 't' | '/' | ':' => 0.4,
                        'm' | 'w' | 'M' | 'W' | '@' => 1.05,
                        'A'..='Z' => 0.81,
                        _ if c.is_ascii() => 0.64,
                        _ => 1.05,
                    };
                if used > width && i > 0 {
                    end = if split > 0 { split } else { i };
                    break;
                }
                if c == ' ' || c == '/' {
                    split = i + 1
                }
            }
            result.push(rest[..end].to_owned());
            rest = &rest[end..];
        }
    }
    result
}

#[test]
fn profile_formats_values_and_keeps_long_paths() {
    let mut fields = vec![];
    field(
        &mut fields,
        "traits",
        &serde_json::json!({"ride":true,"sight_multiplier":1.14999999}),
    );
    assert_eq!(
        fields,
        [
            ("Horse riding".into(), "Yes".into()),
            ("Sight range".into(), "1.15×".into())
        ]
    );
    let path = "Characters/Long file name/森林/".repeat(6);
    assert_eq!(wrap_field(&path, 155., 22.).concat(), path);
}
