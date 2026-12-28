use std::fs::{self, File, OpenOptions};
use std::io::{BufReader, Read};
use std::path::PathBuf;

use directories::ProjectDirs;
use todo_app::task::{Task, TaskList};

pub struct Storage {
    file_path: PathBuf,
}

impl Storage {
    pub fn new() -> Result<Self, String> {
        let project_dir = ProjectDirs::from("com", "AlvaroDiazBarrios", "todo")
            .ok_or_else(|| "Couldn't locate project dir")?;

        let data_dir = project_dir.data_dir();
        fs::create_dir_all(data_dir)
            .map_err(|e| format!("Couldn't create data directory: {}", e))?;
        let file_path = data_dir.join("todo");

        Ok(Storage { file_path })
    }

    pub fn load(&self) -> Result<TaskList, String> {
        let file = self.open_file()?;
        let mut buffer = BufReader::new(file);
        let mut content = String::new();

        buffer
            .read_to_string(&mut content)
            .map_err(|e| format!("Counldn't read content: {e}"))?;

        if content.is_empty() {
            Ok(TaskList::default())
        } else {
            let mut tasks: Vec<Task> = Vec::new();
            for task in content.lines() {
                tasks.push(Task::new(task)?);
            }

            Ok(TaskList::new(tasks))
        }
    }

    pub fn save(&self, list: &TaskList) -> Result<(), String> {
        todo!()
    }

    fn open_file(&self) -> Result<File, String> {
        OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .open(&self.file_path)
            .map_err(|e| format!("Couldn't open file: {e}"))
    }
}
