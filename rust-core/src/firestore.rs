use serde_json::{json, Map, Value};

/// Flatten a Firestore REST Document `{ "name": "...", "fields": { ... } }` into a clean JSON object with `id`.
pub fn parse_firestore_doc(doc: &Value) -> Value {
    let mut out = Map::new();
    if let Some(name) = doc.get("name").and_then(|v| v.as_str()) {
        let id = name.rsplit('/').next().unwrap_or(name);
        out.insert("id".to_string(), Value::String(id.to_string()));
    }
    if let Some(fields) = doc.get("fields").and_then(|v| v.as_object()) {
        for (k, v) in fields {
            out.insert(k.clone(), decode_firestore_value(v));
        }
    }
    Value::Object(out)
}

pub fn decode_firestore_value(v: &Value) -> Value {
    if let Some(obj) = v.as_object() {
        if let Some(s) = obj.get("stringValue") {
            return s.clone();
        }
        if let Some(b) = obj.get("booleanValue") {
            return b.clone();
        }
        if let Some(i) = obj.get("integerValue").and_then(|x| x.as_str()) {
            if let Ok(n) = i.parse::<i64>() {
                return json!(n);
            }
        }
        if let Some(d) = obj.get("doubleValue") {
            return d.clone();
        }
        if let Some(ts) = obj.get("timestampValue") {
            return ts.clone();
        }
        if let Some(arr) = obj
            .get("arrayValue")
            .and_then(|a| a.get("values"))
            .and_then(|vals| vals.as_array())
        {
            return Value::Array(arr.iter().map(decode_firestore_value).collect());
        }
        if let Some(map) = obj
            .get("mapValue")
            .and_then(|m| m.get("fields"))
            .and_then(|f| f.as_object())
        {
            let mut m = Map::new();
            for (k, val) in map {
                m.insert(k.clone(), decode_firestore_value(val));
            }
            return Value::Object(m);
        }
    }
    Value::Null
}

/// Encode a flat JSON object into Firestore REST `{ "fields": { ... } }`
pub fn build_firestore_fields(flat: &Value) -> Value {
    let mut fields = Map::new();
    if let Some(obj) = flat.as_object() {
        for (k, v) in obj {
            fields.insert(k.clone(), encode_firestore_value(v));
        }
    }
    json!({ "fields": fields })
}

pub fn encode_firestore_value(v: &Value) -> Value {
    match v {
        Value::Null => json!({ "nullValue": null }),
        Value::Bool(b) => json!({ "booleanValue": b }),
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                json!({ "integerValue": i.to_string() })
            } else {
                json!({ "doubleValue": n.as_f64().unwrap_or(0.0) })
            }
        }
        Value::String(s) => json!({ "stringValue": s }),
        Value::Array(arr) => json!({
            "arrayValue": {
                "values": arr.iter().map(encode_firestore_value).collect::<Vec<_>>()
            }
        }),
        Value::Object(map) => {
            let mut f = Map::new();
            for (k, val) in map {
                f.insert(k.clone(), encode_firestore_value(val));
            }
            json!({ "mapValue": { "fields": f } })
        }
    }
}

fn build_url(project_id: &str, api_key: &str, path: &str, query: &str) -> String {
    let clean_path = path.trim_start_matches('/');
    let mut url = format!(
        "https://firestore.googleapis.com/v1/projects/{}/databases/(default)/documents/{}",
        project_id, clean_path
    );
    let mut sep = '?';
    if !query.is_empty() {
        url.push(sep);
        url.push_str(query);
        sep = '&';
    }
    if !api_key.trim().is_empty() {
        url.push(sep);
        url.push_str("key=");
        url.push_str(api_key.trim());
    }
    url
}

/// Fetch and flatten a single Firestore document
pub fn fs_get_doc(project_id: &str, api_key: &str, doc_path: &str) -> Result<String, String> {
    let url = build_url(project_id, api_key, doc_path, "");
    let resp = ureq::get(&url)
        .call()
        .map_err(|e| format!("Firestore GET error: {}", e))?;
    let val: Value = resp.into_json().map_err(|e| e.to_string())?;
    Ok(parse_firestore_doc(&val).to_string())
}

/// List and flatten a Firestore collection (users, social_posts, stories, global_chat, group_chats, community_groups, fanpages, etc.)
pub fn fs_list_collection(
    project_id: &str,
    api_key: &str,
    collection_path: &str,
    page_size: i32,
) -> Result<String, String> {
    let ps = page_size.clamp(1, 200);
    let url = build_url(project_id, api_key, collection_path, &format!("pageSize={}", ps));
    let resp = ureq::get(&url)
        .call()
        .map_err(|e| format!("Firestore LIST error: {}", e))?;
    let val: Value = resp.into_json().map_err(|e| e.to_string())?;
    let docs = val
        .get("documents")
        .and_then(|d| d.as_array())
        .map(|arr| arr.iter().map(parse_firestore_doc).collect::<Vec<_>>())
        .unwrap_or_default();
    Ok(Value::Array(docs).to_string())
}

/// Create (POST) a document in a Firestore collection from flat JSON
pub fn fs_add_doc(
    project_id: &str,
    api_key: &str,
    collection_path: &str,
    flat_json: &str,
) -> Result<String, String> {
    let flat: Value = serde_json::from_str(flat_json).map_err(|e| e.to_string())?;
    let payload = build_firestore_fields(&flat);
    let url = build_url(project_id, api_key, collection_path, "");
    let resp = ureq::post(&url)
        .send_json(payload)
        .map_err(|e| format!("Firestore POST error: {}", e))?;
    let val: Value = resp.into_json().map_err(|e| e.to_string())?;
    Ok(parse_firestore_doc(&val).to_string())
}

/// Upsert/Patch a document in Firestore from flat JSON
pub fn fs_patch_doc(
    project_id: &str,
    api_key: &str,
    doc_path: &str,
    flat_json: &str,
) -> Result<String, String> {
    let flat: Value = serde_json::from_str(flat_json).map_err(|e| e.to_string())?;
    let payload = build_firestore_fields(&flat);
    let mask = flat
        .as_object()
        .map(|m| {
            m.keys()
                .map(|k| format!("updateMask.fieldPaths={}", k))
                .collect::<Vec<_>>()
                .join("&")
        })
        .unwrap_or_default();
    let url = build_url(project_id, api_key, doc_path, &mask);
    let resp = ureq::request("PATCH", &url)
        .send_json(payload)
        .map_err(|e| format!("Firestore PATCH error: {}", e))?;
    let val: Value = resp.into_json().map_err(|e| e.to_string())?;
    Ok(parse_firestore_doc(&val).to_string())
}
