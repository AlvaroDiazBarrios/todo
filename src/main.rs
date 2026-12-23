use directories::ProjectDirs;
use std::fs::{self, OpenOptions, create_dir};
use std::io::{BufReader, Read};
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use std::{env, io, process};

fn main() {
    let args: Vec<String> = env::args().collect();
    let todo = match Todo::new() {
        Ok(t) => t,
        Err(e) => {
            eprint!("Error while initializing: {}", e);
            process::exit(1);
        }
    };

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
    todo_path: PathBuf,
}

impl Todo {
    fn new() -> Result<Self, String> {
        let todo_path = Todo::get_todo_path()?;

        let todo_file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .open(&todo_path)
            .expect("Couldn't open todo file");

        let mut buffer = BufReader::new(todo_file);
        let mut content = String::new();
        buffer
            .read_to_string(&mut content)
            .map_err(|e| format!("Couldn't read content: {}", e))?;

        let todo: Vec<String> = content.lines().map(str::to_string).collect();
        Ok(Self { todo, todo_path })
    }

    fn get_todo_path() -> Result<PathBuf, String> {
        let project_dir = ProjectDirs::from("com", "AlvaroDiazBarrios", "todo")
            .ok_or_else(|| "Couldn't locate project dir")?;

        let data_dir = project_dir.data_dir();
        Todo::create_project_directory(data_dir)?;
        let todo_path = data_dir.join("todo.json");
        Ok(todo_path)
    }

    fn create_project_directory(data_dir: &Path) -> Result<(), String> {
        fs::create_dir_all(data_dir).map_err(|e| format!("Couldn't create data directory: {}", e))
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

    fn add(&self, task: &[String]) {
        if task.len() < 1 {
            print!("Please introduce a task");
            return;
        }

        let todo_file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.todo_path)
            .expect("Couldn't open file");

        let mut buffer = BufWriter::new(todo_file);

        let mut line = task.join(" ");
        line.push_str("\n");

        buffer
            .write_all(line.as_bytes())
            .expect("Unable to write data");
    }
}

const HELP_MSG: &str = "Usage: todo [COMMAND] [ARGUMENT]
Avalible commands:
- add [TASK]
- list
- rm  [INDEX]
- help
";

fn print_help() {
    println!("{}", HELP_MSG);
}
