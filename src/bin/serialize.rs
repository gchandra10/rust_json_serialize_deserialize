use serde::Serialize;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Person {
    first_name: String,
    last_name: String,
    id: i32,
    status: bool
}

fn main() {
    let person1 = Person {
        first_name: "Rachel".to_string(),
        last_name: "Green".to_string(),
        id: 1,
        status: true
    };

    let person2 = Person {
        first_name: "Monica".to_string(),
        last_name: "Geller".to_string(),
        id: 2,
        status: true
    };

    let people = vec![person1, person2];

    let json = serde_json::to_string_pretty(&people)
        .expect("Failed to convert to JSON");

    println!("{json}");

    std::fs::write("sample_output.json", json)
        .expect("Failed to write file");
}