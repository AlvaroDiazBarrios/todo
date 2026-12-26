use super::model::Task;

#[derive(Default)]
pub struct TaskList {
    tasks: Vec<Task>,
}

impl TaskList {
    pub fn new(tasks: Vec<Task>) -> Self {
        TaskList { tasks }
    }

    pub fn add(&mut self, description: &str) -> Result<(), String> {
        let task = Task::new(description)?;
        self.tasks.push(task);
        Ok(())
    }

    pub fn remove(&mut self, id: usize) -> Result<(), String> {
        todo!()
    }

    pub fn complete(&mut self, id: usize) -> Result<(), String> {
        todo!()
    }

    pub fn all(&self) -> &[Task] {
        &self.tasks
    }
}
