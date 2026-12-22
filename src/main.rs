use std::fs::OpenOptions;
use std::io::{BufReader, Read};
use std::io::{BufWriter, Write};
use std::{env, io};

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

const TODO_FILE: &str = "~/.local/share/todo/todo_list";

struct Todo {
    todo: Vec<String>,
}

impl Todo {
    fn new() -> Result<Self, String> {
        let todo_file = OpenOptions::new()
            .read(true)
            .open(TODO_FILE)
            .expect("Couldn't open todo file");

        let mut buffer = BufReader::new(todo_file);

        let mut content = String::new();

        buffer.read_to_string(&mut content).unwrap();

        let todo: Vec<String> = content.lines().map(str::to_string).collect();

        Ok(Self { todo })
    }

    fn list(&self) {
        let stdout = io::stdout();
        let mut writer = BufWriter::new(stdout);
        let mut data = String::new();

        for (number, task) in self.todo.iter().enumerate() {
            let number = number + 1;
            data.push_str(format!("{number} {task}\n").as_str());
        }

        writer.write_all(data.as_bytes()).expect("Unable to write");
    }

    fn add(&self, tasks: &[String]) {
        let todo_file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(TODO_FILE)
            .expect("Couldn't open file");

        let mut buffer = BufWriter::new(todo_file);

        for task in tasks {
            let line = format!("{}\n", task);
            buffer
                .write_all(line.as_bytes())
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
