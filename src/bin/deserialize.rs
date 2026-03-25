use serde::{Deserialize, Serialize};
use std::env;
use std::fs;

#[derive(Deserialize, Serialize, Debug)]
#[serde(rename_all = "camelCase")]
struct Person {
    first_name: String,
    last_name: String,
    id: i32,
    status: bool,
}

fn main() {
    let input_path = env::args().nth(1).expect("Provide input JSON path");
    let json_data = fs::read_to_string(&input_path).expect("Failed to read file");

    let people: Vec<Person> =
        serde_json::from_str(&json_data).expect("Invalid JSON");

    for person in people {
        println!("{} {} - {}", person.first_name, person.last_name, person.id);
    }
}