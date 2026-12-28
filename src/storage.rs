use std::fs::{self};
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
        let file_exists = fs::exists(&self.file_path)
            .map_err(|e| format!("Couldn't confirm existance of file. {e}"))?;

        if !file_exists {
            Ok(TaskList::default())
        } else {
            let content = fs::read_to_string(&self.file_path)
                .map_err(|e| format!("Counldn't read content: {e}"))?;
            let deserialized: TaskList =
                serde_json::from_str(&content).map_err(|e| format!("Couldn't deserialize: {e}"))?;
            Ok(deserialized)
        }
    }

    pub fn save(&self, list: &TaskList) -> Result<(), String> {
        let serialized =
            serde_json::to_string_pretty(&list).map_err(|e| format!("Couldn't serialize: {e}"))?;
        fs::write(&self.file_path, serialized).map_err(|e| format!("Couldn't write file: {e}"))?;
        Ok(())
    }
}
