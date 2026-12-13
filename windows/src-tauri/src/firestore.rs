use reqwest::Client;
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
            .expect("reqwest client")
    })
}

fn api_key() -> &'static str {
    option_env!("FIREBASE_API_KEY").unwrap_or("").trim()
}

fn base_url() -> String {
    format!("https://firestore.googleapis.com/v1/projects/{}/databases/(default)/documents", PROJECT_ID)
}

pub fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

pub fn gen_id(prefix: &str) -> String {
    format!("{}_{}_{:08x}", prefix, now_ms(), rand::random::<u32>())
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
        Value::Array(arr) => json!({ "arrayValue": { "values": arr.iter().map(to_fs_value).collect::<Vec<_>>() } }),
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
    let Some(obj) = v.as_object() else { return Value::Null };
    if let Some(s) = obj.get("stringValue") { return s.clone(); }
    if let Some(i) = obj.get("integerValue").and_then(|x| x.as_str()) {
        return json!(i.parse::<i64>().unwrap_or(0));
    }
    if let Some(d) = obj.get("doubleValue") { return d.clone(); }
    if let Some(b) = obj.get("booleanValue") { return b.clone(); }
    if obj.contains_key("nullValue") { return Value::Null; }
    if let Some(arr) = obj.get("arrayValue") {
        let vals = arr.get("values").and_then(|x| x.as_array())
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
            out.insert("_id".into(), json!(id));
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
            if k != "_id" {
                fields.insert(k.clone(), to_fs_value(v));
            }
        }
    }
    json!({ "fields": fields })
}

pub async fn get_doc(path: &str) -> Result<Option<Value>, String> {
    let url = format!("{}/{}?key={}", base_url(), path.trim_start_matches('/'), api_key());
    let resp = client().get(&url).send().await.map_err(|e| e.to_string())?;
    if resp.status().as_u16() == 404 { return Ok(None); }
    if !resp.status().is_success() {
        return Err(resp.text().await.unwrap_or_default());
    }
    let val: Value = resp.json().await.map_err(|e| e.to_string())?;
    Ok(Some(doc_to_json(&val)))
}

pub async fn set_doc(path: &str, data: Value) -> Result<Value, String> {
    let url = format!("{}/{}?key={}", base_url(), path.trim_start_matches('/'), api_key());
    let resp = client().patch(&url).json(&fields_body(&data)).send().await.map_err(|e| e.to_string())?;
    if !resp.status().is_success() {
        return Err(resp.text().await.unwrap_or_default());
    }
    let val: Value = resp.json().await.map_err(|e| e.to_string())?;
    Ok(doc_to_json(&val))
}

pub async fn patch_doc(path: &str, data: Value) -> Result<Value, String> {
    let mut q = vec![format!("key={}", api_key())];
    if let Some(obj) = data.as_object() {
        for k in obj.keys() {
            if k != "_id" { q.push(format!("updateMask.fieldPaths={}", k)); }
        }
    }
    let url = format!("{}/{}?{}", base_url(), path.trim_start_matches('/'), q.join("&"));
    let resp = client().patch(&url).json(&fields_body(&data)).send().await.map_err(|e| e.to_string())?;
    if !resp.status().is_success() {
        return Err(resp.text().await.unwrap_or_default());
    }
    let val: Value = resp.json().await.map_err(|e| e.to_string())?;
    Ok(doc_to_json(&val))
}

pub async fn list_docs(collection: &str, limit: usize) -> Result<Vec<Value>, String> {
    let url = format!("{}/{}?pageSize={}&key={}", base_url(), collection.trim_matches('/'), limit, api_key());
    let resp = client().get(&url).send().await.map_err(|e| e.to_string())?;
    if resp.status().as_u16() == 404 { return Ok(vec![]); }
    if !resp.status().is_success() {
        return Err(resp.text().await.unwrap_or_default());
    }
    let val: Value = resp.json().await.map_err(|e| e.to_string())?;
    let mut docs: Vec<Value> = val.get("documents").and_then(|x| x.as_array())
        .map(|a| a.iter().map(doc_to_json).collect())
        .unwrap_or_default();
    docs.sort_by(|a, b| {
        let ta = i64_f(a, "timestamp").max(i64_f(a, "createdAt"));
        let tb = i64_f(b, "timestamp").max(i64_f(b, "createdAt"));
        tb.cmp(&ta)
    });
    Ok(docs)
}

pub async fn query_eq(collection: &str, field: &str, value: Value) -> Result<Vec<Value>, String> {
    let url = format!("https://firestore.googleapis.com/v1/projects/{}/databases/(default)/documents:runQuery?key={}", PROJECT_ID, api_key());
    let body = json!({
        "structuredQuery": {
            "from": [{ "collectionId": collection }],
            "where": {
                "fieldFilter": {
                    "field": { "fieldPath": field },
                    "op": "EQUAL",
                    "value": to_fs_value(&value)
                }
            },
            "limit": 30
        }
    });
    let resp = client().post(&url).json(&body).send().await.map_err(|e| e.to_string())?;
    if !resp.status().is_success() {
        return Err(resp.text().await.unwrap_or_default());
    }
    let rows: Value = resp.json().await.map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    if let Some(arr) = rows.as_array() {
        for r in arr {
            if let Some(d) = r.get("document") {
                out.push(doc_to_json(d));
            }
        }
    }
    Ok(out)
}

pub fn str_f<'a>(d: &'a Value, k: &str) -> &'a str { d.get(k).and_then(|v| v.as_str()).unwrap_or("") }
pub fn i64_f(d: &Value, k: &str) -> i64 { d.get(k).and_then(|v| v.as_i64()).unwrap_or(0) }
pub fn bool_f(d: &Value, k: &str) -> bool { d.get(k).and_then(|v| v.as_bool()).unwrap_or(false) }
pub fn vec_f(d: &Value, k: &str) -> Vec<String> {
    d.get(k).and_then(|v| v.as_array())
        .map(|a| a.iter().filter_map(|x| x.as_str().map(|s| s.to_string())).collect())
        .unwrap_or_default()
}
