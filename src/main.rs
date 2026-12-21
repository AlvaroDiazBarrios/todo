use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();
    let todo = Todo::new().expect("Couldn't create todo");

    if args.len() > 1 {
        let command = &args[1];

        match &command[..] {
            "add" => println!("Add fn"),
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
        let todo: Vec<String> = vec![String::from("Hola")];
        Ok(Self { todo })
    }

    fn list(&self) {
        for (number, task) in self.todo.iter().enumerate() {
            println!("{} {}", number, task);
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
