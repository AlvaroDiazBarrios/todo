use std::fs;
use std::path::PathBuf;

use directories::ProjectDirs;
use todo_app::task::TaskList;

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
        todo!()
    }

    pub fn save(&self) -> Result<(), String> {
        todo!()
    }
}
