//! nagent - A lightweight task queue and polling agent library
//!
//! This library provides:
//! - Task types for defining work to be executed
//! - A thread-safe TaskQueue for managing pending tasks
//! - An Agent for polling a server for tasks
//! - Utility functions for file system operations
//!
//! # Example
//!
//! ```rust,no_run
//! use nagent::{Command, Task, TaskQueue, Agent, PollingConfig};
//!
//! // Create a task queue
//! let queue = TaskQueue::new();
//! queue.push(Task::new(Command::list_dirs(None)));
//! queue.push(Task::new(Command::ping()));
//!
//! // Create an agent
//! let config = PollingConfig::new("http://localhost:42068");
//! let agent = Agent::new(config);
//! ```

pub mod agent;
pub mod queue;
pub mod types;
pub mod utils;

// Re-export main types for convenience
pub use agent::{Agent, PollingConfig};
pub use queue::TaskQueue;
pub use types::{
    Command, CommandResult, CreateTaskRequest, CreateTaskResponse, DeleteTaskRequest, Task,
};
pub use utils::file_utils;
