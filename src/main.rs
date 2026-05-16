use std::collections::HashMap;
use std::fs::File;
use std::io::Read;
#[derive(Default, Debug, Clone)]
struct Command {
    set: Option<String>,
    get: Option<String>,
    description: Option<String>,
    return_format: Option<String>,
    example: Option<String>,
}

mod generate;
mod parse;

impl Command {
    fn new() -> Self {
        Command {
            ..Default::default()
        }
    }
    fn has_fields_filled(&self) -> bool {
        self.get.is_some() || self.set.is_some()
    }
}

fn main() {
    println!("Parsing programming manual...");

    let mut file = String::new();
    File::open("mso2204-s-programming-manual.txt")
        .unwrap()
        .read_to_string(&mut file)
        .unwrap();

    // find_non_ascii(&mut file);

    let commands = parse::parse_commands(&mut file);

    println!();
    println!("Generating outputs...");
    println!();

    // review_commands(&commands);

    generate::generate_c_impl(commands);
}

#[allow(unused)]
fn find_non_ascii(file: &mut String) {
    let mut non_ascii = HashMap::new();

    for char in file.chars() {
        if !char.is_ascii() {
            if let Some(val) = non_ascii.get_mut(&char) {
                *val += 1;
            } else {
                non_ascii.insert(char, 1);
            }
        }
    }

    for (k, v) in non_ascii {
        println!("{k} : {v}");
    }
}

#[allow(unused)]
fn review_commands(commands: &Vec<Command>) {
    let mut count = 0;
    for cmd in commands {
        if let Some(get) = &cmd.get
            && cmd.description.is_none()
        {
            println!("{get}");
            count += 1;
        }
        if let Some(set) = &cmd.set
            && cmd.description.is_none()
        {
            println!("{set}");
            count += 1;
        }
    }
    println!("Count: {count}");
}
