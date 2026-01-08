#[cfg(test)]
mod tests {
    use crate::types::{Command, CommandResult, Task};

    #[test]
    fn test_command_list_dirs_root() {
        let cmd = Command::list_dirs(None);
        let result = cmd.execute();

        match result {
            CommandResult::Success(value) => {
                assert!(value.get("items").is_some());
                assert!(value.get("count").is_some());
                assert_eq!(value.get("path").unwrap(), "root");
                let count = value.get("count").unwrap().as_i64().unwrap();
                assert!(count > 0, "Should find at least one directory");
            }
            CommandResult::Error(e) => panic!("Expected success, got error: {}", e),
        }
    }

    #[test]
    fn test_command_list_dirs_with_path() {
        let cmd = Command::ListDirs {
            path: Some("/tmp".to_string()),
        };
        let result = cmd.execute();

        match result {
            CommandResult::Success(value) => {
                assert!(value.get("items").is_some());
                assert_eq!(value.get("path").unwrap(), "/tmp");
            }
            CommandResult::Error(e) => panic!("Expected success, got error: {}", e),
        }
    }

    #[test]
    fn test_command_ping() {
        let cmd = Command::ping();
        let result = cmd.execute();

        match result {
            CommandResult::Success(value) => {
                assert_eq!(value.get("status").unwrap(), "ok");
                assert!(value.get("timestamp").is_some());
            }
            CommandResult::Error(e) => panic!("Expected success, got error: {}", e),
        }
    }

    #[test]
    fn test_command_system_info() {
        let cmd = Command::system_info();
        let result = cmd.execute();

        match result {
            CommandResult::Success(value) => {
                assert!(value.get("os").is_some());
                assert!(value.get("arch").is_some());
                assert!(value.get("family").is_some());
            }
            CommandResult::Error(e) => panic!("Expected success, got error: {}", e),
        }
    }

    #[test]
    fn test_command_read_file_success() {
        // Create a temp file to read
        use std::io::Write;
        let mut temp = tempfile::NamedTempFile::new().unwrap();
        writeln!(temp, "test content").unwrap();
        let path = temp.path().to_str().unwrap().to_string();

        let cmd = Command::read_file(&path);
        let result = cmd.execute();

        match result {
            CommandResult::Success(value) => {
                assert!(value.get("content").unwrap().as_str().unwrap().contains("test content"));
                assert!(value.get("size").is_some());
            }
            CommandResult::Error(e) => panic!("Expected success, got error: {}", e),
        }
    }

    #[test]
    fn test_command_read_file_not_found() {
        let cmd = Command::ReadFile {
            path: "/nonexistent/file/path.txt".to_string(),
            encoding: None,
        };
        let result = cmd.execute();

        assert!(result.is_error());
    }

    #[test]
    fn test_command_shell_exec_disabled() {
        let cmd = Command::ShellExec {
            cmd: "ls".to_string(),
            args: vec!["-la".to_string()],
            working_dir: None,
        };
        let result = cmd.execute();

        match result {
            CommandResult::Error(msg) => {
                assert!(msg.contains("disabled"));
            }
            CommandResult::Success(_) => panic!("Shell exec should be disabled"),
        }
    }

    #[test]
    fn test_command_custom_returns_error() {
        let cmd = Command::Custom {
            name: "unknown_command".to_string(),
            args: serde_json::json!({}),
        };
        let result = cmd.execute();

        assert!(result.is_error());
    }

    #[test]
    fn test_command_name() {
        assert_eq!(Command::list_dirs(None).name(), "list_dirs");
        assert_eq!(Command::ping().name(), "ping");
        assert_eq!(Command::system_info().name(), "system_info");
        assert_eq!(Command::read_file("/test").name(), "read_file");
    }

    #[test]
    fn test_task_new() {
        let task = Task::new(Command::ping());
        assert!(!task.id.is_empty());
        assert_eq!(task.command.name(), "ping");
    }

    #[test]
    fn test_task_with_id() {
        let task = Task::with_id("custom-id-123", Command::system_info());
        assert_eq!(task.id, "custom-id-123");
    }

    #[test]
    fn test_task_execute() {
        let task = Task::new(Command::ping());
        let result = task.execute();
        assert!(result.is_success());
    }

    #[test]
    fn test_command_serialization() {
        let cmd = Command::ListDirs {
            path: Some("/home".to_string()),
        };
        let json = serde_json::to_string(&cmd).unwrap();
        assert!(json.contains("list_dirs"));
        assert!(json.contains("/home"));

        let deserialized: Command = serde_json::from_str(&json).unwrap();
        assert_eq!(cmd, deserialized);
    }

    #[test]
    fn test_task_serialization() {
        let task = Task::with_id("test-id", Command::ping());
        let json = serde_json::to_string(&task).unwrap();
        assert!(json.contains("test-id"));
        assert!(json.contains("ping"));

        let deserialized: Task = serde_json::from_str(&json).unwrap();
        assert_eq!(task.id, deserialized.id);
    }

    #[test]
    fn test_command_result_is_success() {
        let success = CommandResult::Success(serde_json::json!({"test": "value"}));
        let error = CommandResult::Error("error message".to_string());

        assert!(success.is_success());
        assert!(!success.is_error());
        assert!(!error.is_success());
        assert!(error.is_error());
    }
}
