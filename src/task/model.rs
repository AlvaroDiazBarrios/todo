use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
enum Priority {
    Low,
    Medium,
    High,
}

#[derive(Serialize, Deserialize)]
pub struct Task {
    description: String,
    done: bool,
    tags: Vec<String>,
    // priority: Priority,
}

impl Task {
    pub fn new(description: &str, tags: Vec<String>) -> Result<Self, String> {
        let description = description.trim();

        if description.is_empty() {
            return Err("The task description is is_empty".to_string());
        }

        Ok(Self {
            description: description.to_string(),
            done: false,
            tags: tags,
        })
    }

    pub fn description(&self) -> &str {
        &self.description
    }

    pub fn set_description(&mut self, description: &str) -> Result<(), String> {
        let description = description.trim();

        if description.is_empty() {
            return Err("The task description is is_empty".to_string());
        }

        self.description = description.to_string();
        Ok(())
    }

    pub fn is_done(&self) -> bool {
        self.done
    }

    pub fn mark_done(&mut self) {
        self.done = true;
    }

    pub fn mark_undone(&mut self) {
        self.done = false;
    }
}
