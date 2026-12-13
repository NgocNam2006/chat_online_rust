use reqwest::blocking::Client;
use serde_json::{json, Map, Value};
use std::sync::OnceLock;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const PROJECT_ID: &str = "chat-online-rust-747";

static HTTP: OnceLock<Client> = OnceLock::new();

fn client() -> &'static Client {
    HTTP.get_or_init(|| {
        Client::builder()
            .timeout(Duration::from_secs(15))
            .build()
            .expect("Failed to build reqwest client")
    })
}

pub fn api_key() -> &'static str {
    option_env!("FIREBASE_API_KEY").unwrap_or("").trim()
}

fn base_url() -> String {
    format!(
        "https://firestore.googleapis.com/v1/projects/{}/databases/(default)/documents",
        PROJECT_ID
    )
}

pub fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

pub fn gen_id(prefix: &str) -> String {
    let r: u32 = rand::random();
    format!("{}_{}_{:08x}", prefix, now_ms(), r)
}

pub fn to_fs_value(v: &Value) -> Value {
    match v {
        Value::Null => json!({ "nullValue": null }),
        Value::Bool(b) => json!({ "booleanValue": b }),
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                json!({ "integerValue": i.to_string() })
            } else if let Some(u) = n.as_u64() {
                json!({ "integerValue": u.to_string() })
            } else {
                json!({ "doubleValue": n.as_f64().unwrap_or(0.0) })
            }
        }
        Value::String(s) => json!({ "stringValue": s }),
        Value::Array(arr) => {
            let vals: Vec<Value> = arr.iter().map(to_fs_value).collect();
            json!({ "arrayValue": { "values": vals } })
        }
        Value::Object(obj) => {
            let mut fields = Map::new();
            for (k, val) in obj {
                fields.insert(k.clone(), to_fs_value(val));
            }
            json!({ "mapValue": { "fields": fields } })
        }
    }
}

pub fn from_fs_value(v: &Value) -> Value {
    let Some(obj) = v.as_object() else {
        return Value::Null;
    };
    if let Some(s) = obj.get("stringValue") {
        return s.clone();
    }
    if let Some(i) = obj.get("integerValue").and_then(|x| x.as_str()) {
        return json!(i.parse::<i64>().unwrap_or(0));
    }
    if let Some(d) = obj.get("doubleValue") {
        return d.clone();
    }
    if let Some(b) = obj.get("booleanValue") {
        return b.clone();
    }
    if obj.contains_key("nullValue") {
        return Value::Null;
    }
    if let Some(ts) = obj.get("timestampValue") {
        return ts.clone();
    }
    if let Some(arr) = obj.get("arrayValue") {
        let vals = arr
            .get("values")
            .and_then(|x| x.as_array())
            .map(|a| a.iter().map(from_fs_value).collect::<Vec<_>>())
            .unwrap_or_default();
        return Value::Array(vals);
    }
    if let Some(map) = obj.get("mapValue") {
        let mut out = Map::new();
        if let Some(fields) = map.get("fields").and_then(|x| x.as_object()) {
            for (k, val) in fields {
                out.insert(k.clone(), from_fs_value(val));
            }
        }
        return Value::Object(out);
    }
    Value::Null
}

pub fn doc_to_json(doc: &Value) -> Value {
    let mut out = Map::new();
    if let Some(name) = doc.get("name").and_then(|x| x.as_str()) {
        if let Some(id) = name.rsplit('/').next() {
            out.insert("_id".to_string(), json!(id));
        }
    }
    if let Some(fields) = doc.get("fields").and_then(|x| x.as_object()) {
        for (k, v) in fields {
            out.insert(k.clone(), from_fs_value(v));
        }
    }
    Value::Object(out)
}

fn fields_body(data: &Value) -> Value {
    let mut fields = Map::new();
    if let Some(obj) = data.as_object() {
        for (k, v) in obj {
            if k == "_id" {
                continue;
            }
            fields.insert(k.clone(), to_fs_value(v));
        }
    }
    json!({ "fields": fields })
}

pub fn get_doc(path: &str) -> Result<Option<Value>, String> {
    let url = format!("{}/{}?key={}", base_url(), path.trim_start_matches('/'), api_key());
    let resp = client().get(&url).send().map_err(|e| format!("Network: {}", e))?;
    if resp.status().as_u16() == 404 {
        return Ok(None);
    }
    if !resp.status().is_success() {
        let txt = resp.text().unwrap_or_default();
        return Err(format!("Firestore GET error: {}", txt));
    }
    let val: Value = resp.json().map_err(|e| format!("JSON: {}", e))?;
    Ok(Some(doc_to_json(&val)))
}

pub fn set_doc(path: &str, data: Value) -> Result<Value, String> {
    let url = format!("{}/{}?key={}", base_url(), path.trim_start_matches('/'), api_key());
    let resp = client()
        .patch(&url)
        .json(&fields_body(&data))
        .send()
        .map_err(|e| format!("Network: {}", e))?;
    if !resp.status().is_success() {
        let txt = resp.text().unwrap_or_default();
        return Err(format!("Firestore SET error: {}", txt));
    }
    let val: Value = resp.json().map_err(|e| format!("JSON: {}", e))?;
    Ok(doc_to_json(&val))
}

pub fn patch_doc(path: &str, data: Value) -> Result<Value, String> {
    let mut query_parts = vec![format!("key={}", api_key())];
    if let Some(obj) = data.as_object() {
        for k in obj.keys() {
            if k != "_id" {
                query_parts.push(format!("updateMask.fieldPaths={}", k));
            }
        }
    }
    let url = format!(
        "{}/{}?{}",
        base_url(),
        path.trim_start_matches('/'),
        query_parts.join("&")
    );
    let resp = client()
        .patch(&url)
        .json(&fields_body(&data))
        .send()
        .map_err(|e| format!("Network: {}", e))?;
    if !resp.status().is_success() {
        let txt = resp.text().unwrap_or_default();
        return Err(format!("Firestore PATCH error: {}", txt));
    }
    let val: Value = resp.json().map_err(|e| format!("JSON: {}", e))?;
    Ok(doc_to_json(&val))
}

pub fn add_doc(collection: &str, doc_id: Option<&str>, data: Value) -> Result<Value, String> {
    let id = doc_id
        .map(|s| s.to_string())
        .unwrap_or_else(|| gen_id("doc"));
    let path = format!("{}/{}", collection.trim_matches('/'), id);
    set_doc(&path, data)
}

pub fn delete_doc(path: &str) -> Result<(), String> {
    let url = format!("{}/{}?key={}", base_url(), path.trim_start_matches('/'), api_key());
    let resp = client().delete(&url).send().map_err(|e| format!("Network: {}", e))?;
    if resp.status().is_success() || resp.status().as_u16() == 404 {
        Ok(())
    } else {
        Err(format!("Firestore DELETE error: {}", resp.text().unwrap_or_default()))
    }
}

pub fn list_docs(collection: &str, page_size: usize) -> Result<Vec<Value>, String> {
    let url = format!(
        "{}/{}?pageSize={}&key={}",
        base_url(),
        collection.trim_matches('/'),
        page_size,
        api_key()
    );
    let resp = client().get(&url).send().map_err(|e| format!("Network: {}", e))?;
    if resp.status().as_u16() == 404 {
        return Ok(vec![]);
    }
    if !resp.status().is_success() {
        let txt = resp.text().unwrap_or_default();
        return Err(format!("Firestore LIST error: {}", txt));
    }
    let val: Value = resp.json().map_err(|e| format!("JSON: {}", e))?;
    let docs = val
        .get("documents")
        .and_then(|x| x.as_array())
        .map(|arr| arr.iter().map(doc_to_json).collect())
        .unwrap_or_default();
    Ok(docs)
}

pub fn query_eq(collection: &str, field: &str, value: &Value) -> Result<Vec<Value>, String> {
    let url = format!(
        "https://firestore.googleapis.com/v1/projects/{}/databases/(default)/documents:runQuery?key={}",
        PROJECT_ID,
        api_key()
    );
    let body = json!({
        "structuredQuery": {
            "from": [{ "collectionId": collection }],
            "where": {
                "fieldFilter": {
                    "field": { "fieldPath": field },
                    "op": "EQUAL",
                    "value": to_fs_value(value)
                }
            },
            "limit": 25
        }
    });
    let resp = client().post(&url).json(&body).send().map_err(|e| format!("Network: {}", e))?;
    if !resp.status().is_success() {
        let txt = resp.text().unwrap_or_default();
        return Err(format!("Firestore QUERY error: {}", txt));
    }
    let rows: Value = resp.json().map_err(|e| format!("JSON: {}", e))?;
    let mut out = Vec::new();
    if let Some(arr) = rows.as_array() {
        for row in arr {
            if let Some(doc) = row.get("document") {
                out.push(doc_to_json(doc));
            }
        }
    }
    Ok(out)
}

pub fn str_field<'a>(doc: &'a Value, key: &str) -> &'a str {
    doc.get(key).and_then(|v| v.as_str()).unwrap_or("")
}

pub fn i64_field(doc: &Value, key: &str) -> i64 {
    doc.get(key).and_then(|v| v.as_i64()).unwrap_or(0)
}

pub fn bool_field(doc: &Value, key: &str) -> bool {
    doc.get(key).and_then(|v| v.as_bool()).unwrap_or(false)
}

pub fn str_vec_field(doc: &Value, key: &str) -> Vec<String> {
    doc.get(key)
        .and_then(|v| v.as_array())
        .map(|a| a.iter().filter_map(|x| x.as_str().map(|s| s.to_string())).collect())
        .unwrap_or_default()
}
