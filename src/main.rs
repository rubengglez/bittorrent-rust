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

// Usage: your_program.sh decode "<encoded_value>"
fn main() {
    let args: Vec<String> = env::args().collect();
    let command = &args[1];

    if command == "decode" {
        // You can use print statements as follows for debugging, they'll be visible when running tests.
        eprintln!("Logs from your program will appear here!");

        let encoded_value = &args[2];
        let Ok(decoded) = serde_bencode::from_str::<i64>(encoded_value) else {
            eprintln!("Failed to decode bencoded value: {}", encoded_value);
            return;
        };

        println!("{}", decoded);
    } else {
        println!("unknown command: {}", args[1])
    }
}
