use serde::{Deserialize, Serialize};

use super::model::Task;

#[derive(Default, Serialize, Deserialize)]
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
        let index = self.check_index(&id)?;
        self.tasks.remove(index);
        Ok(())
    }

    pub fn complete(&mut self, id: usize) -> Result<(), String> {
        self.task_mut(id)?.mark_done();
        Ok(())
    }

    pub fn reopen(&mut self, id: usize) -> Result<(), String> {
        self.task_mut(id)?.mark_undone();
        Ok(())
    }

    pub fn edit_task(&mut self, id: usize, description: &str) -> Result<(), String> {
        self.task_mut(id)?.set_description(description)?;
        Ok(())
    }

    pub fn all(&self) -> &[Task] {
        &self.tasks
    }

    fn check_index(&self, id: &usize) -> Result<usize, String> {
        id.checked_sub(1)
            .filter(|i| i < &self.tasks.len())
            .ok_or_else(|| format!("Invalid index: {id}"))
    }

    fn task_mut(&mut self, id: usize) -> Result<&mut Task, String> {
        let index = self.check_index(&id)?;
        Ok(&mut self.tasks[index])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retrieve_empty_list() {
        let list = TaskList::default();
        let values = list.all();

        assert!(values.is_empty());
        assert_eq!(values.len(), 0);
    }

    #[test]
    fn add_new_task() {
        let mut list = TaskList::default();
        let result = list.add("Tarea 1");

        assert!(result.is_ok());
        assert_eq!(list.tasks[0].description(), "Tarea 1");
    }

    #[test]
    fn check_all_with_task() {
        let mut list = TaskList::default();
        list.add("Tarea 1").unwrap();
        list.add("Tarea 2").unwrap();

        assert_eq!(list.all().len(), 2);
    }

    #[test]
    fn remove_task_valid_id() {
        let mut list = TaskList::default();
        list.add("Tarea 1").unwrap();
        list.add("Tarea 2").unwrap();

        assert_eq!(list.all().len(), 2);

        let result = list.remove(2);

        assert!(result.is_ok());
        assert_eq!(list.all().len(), 1)
    }

    #[test]
    fn remove_task_reorder_ids() {
        let mut list = TaskList::default();
        list.add("Tarea 1").unwrap();
        list.add("Tarea 2").unwrap();
        list.add("Tarea 3").unwrap();

        assert_eq!(list.all().len(), 3);

        let result = list.remove(2);

        assert!(result.is_ok());
        assert_eq!(result.unwrap().description(), "Tarea 2");
        assert_eq!(list.all().len(), 2);
        assert_eq!(list.tasks[0].description(), "Tarea 1");
        assert_eq!(list.tasks[1].description(), "Tarea 3");
    }

    #[test]
    fn remove_task_invalid_id() {
        let mut list = TaskList::default();
        list.add("Tarea 1").unwrap();
        list.add("Tarea 2").unwrap();

        assert_eq!(list.all().len(), 2);

        let result = list.remove(3);

        assert!(result.is_err());
        assert_eq!(list.all().len(), 2)
    }

    #[test]
    fn edit_task() {
        let mut list = TaskList::default();
        list.add("Tarea 2").unwrap();

        let result = list.edit_task(1, "Tarea 1");

        assert!(result.is_ok());
        assert_eq!(list.tasks[0].description(), "Tarea 1");
    }
}
