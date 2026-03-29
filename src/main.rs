use std::{collections::HashMap, fs};

use serde_json::{Value, Map};

struct Category {
    name: String,
    icon: String,
    description: String,
    parent: String,
    sortnum: i64,
    entries: Vec<String>
}

fn get(
    path_str: &str,
    map: &Map<String, Value>,
    key: &str,
    panic: bool
) -> Value {
    match map.get(key) {
        Some(value) => value.to_owned(),
        None => if panic { panic!("Could not parse file \"{path_str}\" as category: {key} not found.") } else { Value::Null }
    }
}

fn get_str(
    path_str: &str,
    map: &Map<String, Value>,
    key: &str,
    panic: bool
) -> String {
    match get(path_str, map, key, panic).as_str() {
        Some(value) => value,
        None => if panic { panic!("Could not parse file \"{path_str}\" as category: {key} was not a string.") } else { "" }
    }.to_string()
}

fn get_i64(
    path_str: &str,
    map: &Map<String, Value>,
    key: &str,
    panic: bool
) -> i64 {
    match get(path_str, map, key, panic).as_i64() {
        Some(value) => value,
        None => if panic { panic!("Could not parse file \"{path_str}\" as category: {key} was not an integer.") } else { 0 }
    }
}

fn parse_category_file(
    path_str: &str,
    file: &Map<String, Value>
) -> Category {
    Category {
        name: get_str(path_str, file, "name", true),
        icon: get_str(path_str, file, "icon", true),
        description: get_str(path_str, file, "description", true),
        parent: get_str(path_str, file, "parent", false),
        sortnum: get_i64(path_str, file, "sortnum", true),
        entries: vec![]
    }
}

fn parse_categories(
    book_dir: String,
    categories_base_dir: &str
) -> HashMap<String, Category> {
    let mut map: HashMap<String, Category> = HashMap::new();

    let dir_path = book_dir.clone() + "/categories/" + categories_base_dir;
    let dir = match fs::read_dir(&dir_path) {
        Ok(gud) => gud,
        Err(err) => panic!("Could not read directory \"{dir_path}\": {err}")
    };

    for category_result in dir {

        let category_direntry = match category_result {
            Ok(gud) => gud,
            Err(err) => panic!("Could not read directory \"{dir_path}\": {err}")
        };

        let path = category_direntry.path();
        let file_name = path.iter().last().unwrap().to_str().unwrap();
        let path_str = path.to_str().unwrap();

        if path.is_dir() {
            for entry in parse_categories(book_dir.clone(), &(categories_base_dir.to_string() + file_name + "/")) {
                map.insert(entry.0, entry.1);
            }
            continue;
        }

        let json_str = match fs::read_to_string(&path) {
            Ok(contents) => contents,
            Err(err) => panic!("Could not read file \"{path_str}\": {err}")
        };

        let json = match serde_json::from_str::<Value>(json_str.as_str()) {
            Ok(value) => match value {
                Value::Object(map) => map,
                _ => panic!("Could not parse file \"{path_str}\" as a JSON object.")
            },
            Err(err) => panic!("Could not parse file \"{path_str}\" to JSON: {err}")
        };

        let category = parse_category_file(path_str, &json);

        map.insert(categories_base_dir.to_string() + file_name, category);
    }

    map
}

fn parse_book(
    book_dir: String
) -> HashMap<String, Category> {
    let categories = parse_categories(book_dir, "");
    
    categories
}

fn main() {
    let categories = parse_book(String::from("hexbook"));
    for entry in categories.into_iter() {
        println!("{}: {}", entry.0, entry.1.name);
    }
    println!("Hello, world!");
}
