use serde::{Deserialize, Serialize};

/// Available commands that an agent can execute.
/// Each variant carries its own typed arguments for type safety.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Command {
    /// List directories at a given path (or filesystem root if no path provided)
    ListDirs {
        #[serde(default)]
        path: Option<String>,
    },

    /// Read a file and return its contents
    ReadFile {
        path: String,
        #[serde(default)]
        encoding: Option<String>,
    },

    /// Execute a shell command (use with caution)
    ShellExec {
        cmd: String,
        #[serde(default)]
        args: Vec<String>,
        #[serde(default)]
        working_dir: Option<String>,
    },

    /// Get system information
    SystemInfo,

    /// Ping/health check
    Ping,

    /// Custom command for extensibility (falls back for unknown commands)
    Custom {
        name: String,
        #[serde(default)]
        args: serde_json::Value,
    },
}

impl Command {
    /// Execute the command and return a result
    pub fn execute(&self) -> CommandResult {
        match self {
            Command::ListDirs { path } => {
                match crate::utils::file_utils::list_directories(path.as_deref()) {
                    Ok(items) => CommandResult::Success(serde_json::json!({
                        "items": items,
                        "count": items.len(),
                        "path": path.as_deref().unwrap_or("root"),
                    })),
                    Err(e) => CommandResult::Error(format!("Failed to list directories: {}", e)),
                }
            }

            Command::ReadFile { path, encoding } => {
                match std::fs::read_to_string(path) {
                    Ok(content) => CommandResult::Success(serde_json::json!({
                        "path": path,
                        "content": content,
                        "encoding": encoding.as_deref().unwrap_or("utf-8"),
                        "size": content.len(),
                    })),
                    Err(e) => CommandResult::Error(format!("Failed to read file '{}': {}", path, e)),
                }
            }

            Command::ShellExec { cmd, args, working_dir: _ } => {
                // For security, this is a placeholder - actual implementation
                // should have proper sandboxing/whitelisting
                CommandResult::Error(format!(
                    "Shell execution disabled for security. Command: {} {:?}",
                    cmd, args
                ))
            }

            Command::SystemInfo => {
                CommandResult::Success(serde_json::json!({
                    "os": std::env::consts::OS,
                    "arch": std::env::consts::ARCH,
                    "family": std::env::consts::FAMILY,
                }))
            }

            Command::Ping => {
                CommandResult::Success(serde_json::json!({
                    "status": "ok",
                    "timestamp": chrono::Utc::now().to_rfc3339(),
                }))
            }

            Command::Custom { name, args } => {
                CommandResult::Error(format!("Unknown command: {} with args: {}", name, args))
            }
        }
    }

    /// Get the string name of the command
    pub fn name(&self) -> &str {
        match self {
            Command::ListDirs { .. } => "list_dirs",
            Command::ReadFile { .. } => "read_file",
            Command::ShellExec { .. } => "shell_exec",
            Command::SystemInfo => "system_info",
            Command::Ping => "ping",
            Command::Custom { name, .. } => name.as_str(),
        }
    }

    /// Create a ListDirs command
    pub fn list_dirs(path: Option<String>) -> Self {
        Command::ListDirs { path }
    }

    /// Create a ReadFile command
    pub fn read_file(path: impl Into<String>) -> Self {
        Command::ReadFile {
            path: path.into(),
            encoding: None,
        }
    }

    /// Create a Ping command
    pub fn ping() -> Self {
        Command::Ping
    }

    /// Create a SystemInfo command
    pub fn system_info() -> Self {
        Command::SystemInfo
    }
}

impl std::fmt::Display for Command {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.name())
    }
}

/// Result of executing a command
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum CommandResult {
    Success(serde_json::Value),
    Error(String),
}

impl CommandResult {
    pub fn is_success(&self) -> bool {
        matches!(self, CommandResult::Success(_))
    }

    pub fn is_error(&self) -> bool {
        matches!(self, CommandResult::Error(_))
    }
}

/// A task to be executed by an agent.
/// The command carries its own typed arguments.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Task {
    pub id: String,
    pub command: Command,
}

impl Task {
    /// Create a new task with a generated UUID
    pub fn new(command: Command) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            command,
        }
    }

    /// Create a new task with a specific ID
    pub fn with_id(id: impl Into<String>, command: Command) -> Self {
        Self {
            id: id.into(),
            command,
        }
    }

    /// Execute this task's command
    pub fn execute(&self) -> CommandResult {
        self.command.execute()
    }
}

/// Request to create a new task
#[derive(Debug, Deserialize)]
pub struct CreateTaskRequest {
    #[serde(flatten)]
    pub command: Command,
}

/// Response after creating a task
#[derive(Debug, Serialize)]
pub struct CreateTaskResponse {
    pub id: String,
    pub message: String,
}

/// Request to delete a task
#[derive(Debug, Deserialize)]
pub struct DeleteTaskRequest {
    pub id: String,
}
