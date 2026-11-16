use std::env;

use serde_bencode;

// fn decode_bencoded_value(encoded_value: &str) -> serde_json::Value {
//     // If encoded_value starts with a digit, it's a number
//     if encoded_value.chars().next().unwrap().is_ascii_digit() {
//         // Example: "5:hello" -> "hello"
//         let colon_index = encoded_value.find(':').unwrap();
//         let number_string = &encoded_value[..colon_index];
//         let number = number_string.parse::<usize>().unwrap();
//         let string = &encoded_value[colon_index + 1..colon_index + 1 + number];
//         serde_json::Value::String(string.to_string())
//     } else {
//         panic!("Unhandled encoded value: {}", encoded_value)
//     }
// }

#[derive(serde::Deserialize, Debug)]
struct Data {
    integer_value: Option<i64>,
    string_vale: Option<String>,
}

// Usage: your_program.sh decode "<encoded_value>"
fn main() {
    let args: Vec<String> = env::args().collect();
    let command = &args[1];

    if command == "decode" {
        // You can use print statements as follows for debugging, they'll be visible when running tests.
        eprintln!("Logs from your program will appear here!");

        let encoded_value = &args[2];
        let Ok(decoded) = serde_bencode::from_str::<Data>(encoded_value) else {
            eprintln!("Failed to decode bencoded value: {}", encoded_value);
            return;
        };

        if decoded.integer_value.is_some() {
            println!("Decoded integer value: {}", decoded.integer_value.unwrap());
        } else if decoded.string_vale.is_some() {
            println!(
                "Decoded string value: {}",
                decoded.string_vale.as_ref().unwrap()
            );
        } else {
            println!("Decoded value is empty");
        }
    } else {
        println!("unknown command: {}", args[1])
    }
}
