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

    pub fn add(&mut self, description: &str, tags: Vec<String>) -> Result<(), String> {
        let task = Task::new(description, tags)?;
        self.tasks.push(task);
        Ok(())
    }

    pub fn remove(&mut self, id: usize) -> Result<(), String> {
        let index = self.check_index(&id, |t| !t.is_done())?;
        self.tasks.remove(index);
        Ok(())
    }

    pub fn complete(&mut self, id: usize) -> Result<(), String> {
        self.task_mut(id, |t| !t.is_done())?.mark_done();
        Ok(())
    }

    pub fn reopen(&mut self, id: usize) -> Result<(), String> {
        self.task_mut(id, |t| t.is_done())?.mark_undone();
        Ok(())
    }

    pub fn edit_task(&mut self, id: usize, description: &str) -> Result<(), String> {
        self.task_mut(id, |t| !t.is_done())?
            .set_description(description)?;
        Ok(())
    }

    pub fn clear_completes(&mut self) {
        self.tasks.retain(|t| !t.is_done());
    }

    pub fn all(&self) -> &[Task] {
        &self.tasks
    }

    fn check_index(&self, id: &usize, predicate: fn(&Task) -> bool) -> Result<usize, String> {
        let filterd_list = &self.tasks.iter().filter(|t| predicate(t)).count();
        id.checked_sub(1)
            .filter(|i| i < &filterd_list)
            .ok_or_else(|| format!("Invalid index: {id}"))
    }

    fn task_mut(&mut self, id: usize, predicate: fn(&Task) -> bool) -> Result<&mut Task, String> {
        let index = self.check_index(&id, predicate)?;
        let filtered_task = self
            .tasks
            .iter_mut()
            .filter(|t| predicate(t))
            .nth(index)
            .ok_or_else(|| "Couldn't locate task")?;
        Ok(filtered_task)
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
