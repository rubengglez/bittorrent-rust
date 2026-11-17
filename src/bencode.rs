use anyhow::{Context, Result};
use serde_bencode::value::Value as BValue;
use serde_json::Value as JValue;

pub fn decode(input: &[u8]) -> Result<BValue> {
    serde_bencode::from_bytes(input).context("invalid bencode {input}")
}

pub fn to_json(value: BValue) -> JValue {
    match value {
        BValue::Bytes(bytes) => match String::from_utf8(bytes) {
            Ok(text) => JValue::String(text),
            Err(err) => JValue::String(hex::encode(err.into_bytes())),
        },
        BValue::Int(i) => JValue::Number(i.into()),
        BValue::List(items) => JValue::Array(items.into_iter().map(to_json).collect()),
        BValue::Dict(map) => JValue::Object(
            map.into_iter()
                .map(|(k, v)| (key_to_string(&k), to_json(v)))
                .collect(),
        ),
    }
}

fn key_to_string(key: &[u8]) -> String {
    match std::str::from_utf8(key) {
        Ok(text) => text.to_owned(),
        Err(_) => hex::encode(key),
    }
}
