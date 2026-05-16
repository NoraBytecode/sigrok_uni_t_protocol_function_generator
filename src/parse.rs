use crate::Command;
use ParseStep::{CommandName, Description, Example, Return, Unknown};

pub enum ParseStep {
    CommandName,
    Description,
    Return,
    Example,
    Unknown,
}

pub fn parse_commands(file: &mut String) -> Vec<Command> {
    let debug_cmd = false;
    let debug_description = false;
    let debug_example = false;
    let debug_return = false;
    let debug_state = false;
    let debug_ignored_lines = false;
    let mut commands = vec![];
    let mut current_command = Command::new();
    let mut step = Unknown;

    let mut lines = file.lines();
    while let Some(line) = lines.next() {
        let line = line.trim();
        if line == "Command format:" {
            if current_command.has_fields_filled() {
                commands.push(current_command);
                current_command = Command::new();
            }
            step = CommandName;
            if debug_state {
                println!("START NAME:");
            }
        } else if line == "Functional description:" {
            step = Description;
            if debug_state {
                println!("START DESC:");
            }
        } else if line == "Return format:" {
            step = Return;
            if debug_state {
                println!("START RETN:");
            }
        } else if line == "For example:" {
            step = Example;
            if debug_state {
                println!("START EXAM:");
            }
        } else if line.ends_with(":") && debug_ignored_lines {
            panic!("Unexpected header: {line}");
        } else {
            match step {
                CommandName if !line.is_empty() => {
                    if line.starts_with([':', '*']) {
                        if line.ends_with('?') {
                            current_command.get = Some(line.to_owned());
                            if debug_cmd {
                                println!("GET: {line}");
                            }
                        } else {
                            current_command.set = Some(line.to_owned());
                            if debug_cmd {
                                println!("SET: {line}");
                            }
                        }
                    } else if let Some(set) = current_command.set.as_mut()
                        && !line.ends_with("?")
                    {
                        set.push(' ');
                        set.push_str(line);
                        if debug_cmd {
                            println!("Param: {line}");
                        }
                    } else {
                        panic!("Unexpected: {line}")
                    }
                }
                Description if !line.is_empty() => {
                    if line.starts_with("*") || line.starts_with(":") {
                        if debug_description || debug_ignored_lines {
                            println!("Command in description: {line}");
                        }
                    } else {
                        current_command
                            .description
                            .get_or_insert_default()
                            .push_str(&format!("\n{line}"));
                        if debug_description {
                            println!("DESC: {line}");
                        }
                    }
                }
                Return if !line.is_empty() => {
                    if line.starts_with("*") || line.starts_with(":") {
                        if debug_return || debug_ignored_lines {
                            println!("Command in return: {line}");
                        }
                    } else {
                        current_command
                            .return_format
                            .get_or_insert_default()
                            .push_str(&format!("\n{line}"));
                        if debug_return {
                            println!("RETN: {line}");
                        }
                    }
                }
                Example if !line.is_empty() => {
                    current_command
                        .example
                        .get_or_insert_default()
                        .push_str(&format!("\n{line}"));
                    if debug_example {
                        println!("EXAM: {line}");
                    }
                }
                Unknown => {
                    if !line.is_empty() {
                        println!("Unknown: {line}");
                    }
                }
                _ => {
                    if debug_ignored_lines && !line.is_empty() {
                        println!("Ign: {line}");
                    }
                }
            }
        }
    }
    commands
}
