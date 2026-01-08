use crate::types::Task;
use std::sync::{Arc, Mutex};

/// Thread-safe task queue for managing pending tasks
#[derive(Debug, Clone)]
pub struct TaskQueue {
    inner: Arc<Mutex<Vec<Task>>>,
}

impl Default for TaskQueue {
    fn default() -> Self {
        Self::new()
    }
}

impl TaskQueue {
    /// Create a new empty task queue
    pub fn new() -> Self {
        Self {
            inner: Arc::new(Mutex::new(Vec::new())),
        }
    }

    /// Add a task to the queue
    pub fn push(&self, task: Task) {
        let mut queue = self.inner.lock().unwrap();
        queue.push(task);
    }

    /// Get all tasks in the queue (for polling)
    pub fn get_all(&self) -> Vec<Task> {
        let queue = self.inner.lock().unwrap();
        queue.clone()
    }

    /// Remove a task by ID, returns the removed task if found
    pub fn remove(&self, id: &str) -> Option<Task> {
        let mut queue = self.inner.lock().unwrap();
        if let Some(index) = queue.iter().position(|t| t.id == id) {
            Some(queue.remove(index))
        } else {
            None
        }
    }

    /// Clear all tasks from the queue, returns count of cleared tasks
    pub fn clear(&self) -> usize {
        let mut queue = self.inner.lock().unwrap();
        let count = queue.len();
        queue.clear();
        count
    }

    /// Get the number of tasks in the queue
    pub fn len(&self) -> usize {
        let queue = self.inner.lock().unwrap();
        queue.len()
    }

    /// Check if the queue is empty
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}
