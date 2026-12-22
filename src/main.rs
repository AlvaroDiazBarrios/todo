use std::env;
use std::fs::OpenOptions;
use std::io::{BufWriter, Write};

fn main() {
    let args: Vec<String> = env::args().collect();
    let todo = Todo::new().expect("Couldn't create Todo");

    if args.len() > 1 {
        let command = &args[1];

        match &command[..] {
            "add" => todo.add(&args[2..]),
            "list" => todo.list(),
            "rm" => println!("Rm fn"),
            "help" => print_help(),
            _ => {}
        }
    } else {
        print_help();
    }
}

struct Todo {
    todo: Vec<String>,
}

impl Todo {
    fn new() -> Result<Self, String> {
        let todo: Vec<String> = Vec::new();
        Ok(Self { todo })
    }

    fn list(&self) {
        for (number, task) in self.todo.iter().enumerate() {
            println!("{} {}", number, task);
        }
    }

    fn add(&self, tasks: &[String]) {
        let todo_file = OpenOptions::new()
            .create(true)
            .append(true)
            .open("test")
            .expect("Couldn't open file");

        let mut buffer = BufWriter::new(todo_file);

        for task in tasks {
            buffer
                .write_all(task.as_bytes())
                .expect("Unable to write data");
        }
    }
}

const HELP_MSG: &str = "Usage: todo [COMMAND] [ARGUMENT]
Avalible commands:
- add [TASK/S]
- rm  [INDEX]
- help
";

fn print_help() {
    println!("{}", HELP_MSG);
}
