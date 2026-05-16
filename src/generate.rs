use std::fs::{File, OpenOptions};
use std::io::Write;
use crate::Command;

pub fn write_get_body(p0: String, p1: String) {
    todo!()
}

pub fn write_set_body(p0: String, p1: String, p2: Vec<String>) {
    todo!()
}

pub fn write_documentation(mut out: &mut MyFile, description: &Option<String>, return_format: &Option<String>, example: &Option<String>, params: &Vec<String>) {
    let description = description.clone().unwrap();
    out.write("/**\n");
    out.write(format!(" * {description}\n"));
    out.write(" *\n");
    for param in params {
        out.write(format!(" * @param {param}\n"));
    }
    if !params.is_empty() {
        out.write(" * \n");
    }

    if let Some(return_format) = return_format {
        write_return_format(&mut out, return_format);
    }
    if let Some(example) = example {
        write_example(&mut out, example);
    }
    out.write(" */\n");
}

pub fn parse_func_name(command: &str) -> (String, Vec<String>) {
    let mut args = command.split_ascii_whitespace();
    let func_name = args
        .next()
        .unwrap()
        .to_owned()
        .replace(":", "_")
        .replace(' ', "")
        .to_lowercase();
    let func_name = func_name.trim_start_matches('_').to_owned();
    let mut params = Vec::new();
    while let Some(arg) = args.next() {
        params.push(arg.trim().to_owned());
    }

    (func_name, params)
}

fn write_example(out: &mut MyFile, example: &str) {
    out.write(" *\n");
    out.write(" * Example:\n");
    let mut lines = example.trim().lines();
    while let Some(line) = lines.next() {
        out.write(format!(" * {}\n", line.trim()));
    }
}

fn write_return_format(out: &mut MyFile, return_format: &str) {
    let mut lines = return_format.trim().lines();
    if let Some(line) = lines.next() {
        out.write(format!(
            " * @return {}\n",
            line.trim_start_matches("Query returns ")
        ));
    }
    while let Some(line) = lines.next() {
        out.write(format!(" * {}\n", line.trim()));
    }
    out.write(" * \n");
}

pub struct MyFile(pub File);

impl MyFile {
    fn write(&mut self, string: impl ToString) {
        self.0.write_all(string.to_string().as_bytes()).unwrap();
    }
}

pub fn generate_c_impl(commands: Vec<Command>) {
    let mut out = MyFile(
        OpenOptions::new()
            .create(true)
            .write(true)
            .open("output.c")
            .unwrap(),
    );

    for Command {
        set,
        get,
        description,
        return_format,
        example,
    } in commands
    {
        if set.is_none() && get.is_none() {
            panic!("WTF?");
        }

        if let Some(command) = set {
            let (func_name, params) = parse_func_name(&command);
            write_documentation(&mut out, &description, &return_format, &example, &params);
            let func_name = format!("set_{func_name}");
            write_set_body(func_name, command, params);
        }
        if let Some(command) = get {
            let (func_name, params) = parse_func_name(&command);
            write_documentation(&mut out, &description, &return_format, &example, &params);
            let func_name = format!("get_{func_name}");
            write_get_body(func_name, command);
        }
    }
}
