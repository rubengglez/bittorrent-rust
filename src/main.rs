use std::env;

use anyhow::{bail, Context, Result};
use serde_bencode::value::Value as BValue;
use serde_json::Value as JValue;

fn decode_bencoded_value(encoded: &str) -> Result<JValue> {
    let value: BValue = serde_bencode::from_str(encoded)
        .with_context(|| format!("invalid bencode: {encoded}"))?;
    Ok(to_json(value))
}

fn to_json(value: BValue) -> JValue {
    match value {
        BValue::Bytes(b) => JValue::String(String::from_utf8_lossy(&b).into_owned()),
        BValue::Int(i) => JValue::Number(i.into()),
        BValue::List(items) => JValue::Array(items.into_iter().map(to_json).collect()),
        BValue::Dict(map) => JValue::Object(
            map.into_iter()
                .map(|(k, v)| (String::from_utf8_lossy(&k).into_owned(), to_json(v)))
                .collect(),
        ),
    }
}

// Usage: your_program.sh decode "<encoded_value>"
fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("decode") => {
            let encoded = args.get(2).context("missing <encoded_value>")?;
            println!("{}", decode_bencoded_value(encoded)?);
        }
        Some(cmd) => bail!("unknown command: {cmd}"),
        None => bail!("usage: <command> [args]"),
    }
    Ok(())
}
