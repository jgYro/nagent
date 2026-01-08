# nagent

A type-safe distributed task execution library and system written in Rust. This crate provides a command-based task queue with strongly-typed arguments, polling agents, and HTTP server components.

## Features

- **Type-safe Commands**: Commands are represented as enums with typed arguments, ensuring compile-time safety
- **Thread-safe TaskQueue**: Concurrent task management using `Arc<Mutex<>>`
- **Polling Agent**: Configurable agent that polls a server for tasks
- **HTTP Server**: Actix-web based task queue server with CORS support
- **Extensible**: Easy to add new commands with the enum pattern

## Installation

### As a Library Dependency

Add to your `Cargo.toml`:

```toml
# Local path (development)
nagent = { path = "/path/to/nagent", version = "0.1.0" }

# Git URL (deployment)
nagent = { git = "https://github.com/YOUR_ORG/nagent", version = "0.1.0" }
```

### Building from Source

```bash
git clone <repository>
cd nagent
cargo build --release
```

## Quick Start

### Using as a Library

```rust
use nagent::{Command, Task, TaskQueue, Agent, PollingConfig, CommandResult};

// Create a task queue
let queue = TaskQueue::new();

// Create tasks with typed commands
queue.push(Task::new(Command::list_dirs(None)));
queue.push(Task::new(Command::ping()));
queue.push(Task::new(Command::ReadFile {
    path: "/etc/hostname".to_string(),
    encoding: None,
}));

// Execute a command directly
let cmd = Command::system_info();
match cmd.execute() {
    CommandResult::Success(value) => println!("Result: {}", value),
    CommandResult::Error(msg) => eprintln!("Error: {}", msg),
}

// Create a polling agent
let config = PollingConfig::new("http://localhost:42068")
    .with_interval(std::time::Duration::from_secs(10));
let agent = Agent::new(config);
```

### Running the Server and Agent

Start the server:
```bash
RUST_LOG=info cargo run --bin nagent-server
```

Start the agent:
```bash
RUST_LOG=info cargo run --bin nagent-agent
```

## API Reference

### Server Endpoints

The server listens on `127.0.0.1:42068`:

| Endpoint | Method | Description |
|----------|--------|-------------|
| `/tasks/create` | POST | Create a new task |
| `/tasks/delete` | POST | Delete a task by ID |
| `/tasks/clear` | POST | Clear all tasks from queue |
| `/tasks/poll/` | GET | Retrieve all queued tasks |

### Command Types

| Command | Description | Arguments |
|---------|-------------|-----------|
| `ListDirs` | List directories at a path | `path: Option<String>` |
| `ReadFile` | Read file contents | `path: String`, `encoding: Option<String>` |
| `ShellExec` | Execute shell command (disabled) | `cmd: String`, `args: Vec<String>`, `working_dir: Option<String>` |
| `SystemInfo` | Get system information | None |
| `Ping` | Health check | None |
| `Custom` | Extensibility fallback | `name: String`, `args: serde_json::Value` |

### JSON API Examples

Create a ListDirs task:
```bash
curl -X POST http://127.0.0.1:42068/tasks/create \
  -H "Content-Type: application/json" \
  -d '{"type": "list_dirs", "path": "/home"}'
```

Create a Ping task:
```bash
curl -X POST http://127.0.0.1:42068/tasks/create \
  -H "Content-Type: application/json" \
  -d '{"type": "ping"}'
```

Create a SystemInfo task:
```bash
curl -X POST http://127.0.0.1:42068/tasks/create \
  -H "Content-Type: application/json" \
  -d '{"type": "system_info"}'
```

Create a ReadFile task:
```bash
curl -X POST http://127.0.0.1:42068/tasks/create \
  -H "Content-Type: application/json" \
  -d '{"type": "read_file", "path": "/etc/hostname"}'
```

Poll for tasks:
```bash
curl http://127.0.0.1:42068/tasks/poll/
```

---

## Adding New Commands

This section provides detailed guidelines for extending nagent with new commands.

### Step 1: Define the Command Variant

Add your new command to the `Command` enum in `src/types/task.rs`:

```rust
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Command {
    // Existing commands...

    /// Your new command with typed arguments
    MyNewCommand {
        /// Required argument
        required_arg: String,

        /// Optional argument with default value
        #[serde(default)]
        optional_arg: Option<i32>,

        /// Optional list argument
        #[serde(default)]
        items: Vec<String>,
    },
}
```

**Important**: Use `#[serde(default)]` for optional fields to ensure proper JSON deserialization.

### Step 2: Implement the Execute Logic

Add the execution logic to the `execute()` method:

```rust
impl Command {
    pub fn execute(&self) -> CommandResult {
        match self {
            // Existing match arms...

            Command::MyNewCommand { required_arg, optional_arg, items } => {
                // Validate inputs
                if required_arg.is_empty() {
                    return CommandResult::Error("required_arg cannot be empty".to_string());
                }

                // Perform the operation
                let result = perform_my_operation(required_arg, optional_arg, items);

                match result {
                    Ok(data) => CommandResult::Success(serde_json::json!({
                        "status": "completed",
                        "data": data,
                        "items_processed": items.len(),
                    })),
                    Err(e) => CommandResult::Error(format!("Operation failed: {}", e)),
                }
            }
        }
    }
}
```

### Step 3: Update the `name()` Method

Add your command name to the `name()` method:

```rust
pub fn name(&self) -> &str {
    match self {
        // Existing arms...
        Command::MyNewCommand { .. } => "my_new_command",
    }
}
```

### Step 4: Add a Constructor (Optional)

Add a convenience constructor for your command:

```rust
impl Command {
    /// Create a MyNewCommand with default optional values
    pub fn my_new_command(required_arg: impl Into<String>) -> Self {
        Command::MyNewCommand {
            required_arg: required_arg.into(),
            optional_arg: None,
            items: vec![],
        }
    }
}
```

### Step 5: Add Utility Functions (If Needed)

If your command needs helper functions, add them to `src/utils/`:

```rust
// src/utils/my_utils.rs
pub fn perform_my_operation(
    arg: &str,
    opt: &Option<i32>,
    items: &[String],
) -> Result<String, std::io::Error> {
    // Implementation...
    Ok("result".to_string())
}
```

Then export in `src/utils/mod.rs`:
```rust
pub mod file_utils;
pub mod my_utils;

pub use file_utils::list_directories;
pub use my_utils::perform_my_operation;
```

---

## Writing Tests for New Commands

All command tests are located in `src/types/tests.rs`.

### Test Template

Use this template for each new command:

```rust
#[test]
fn test_command_my_new_command_success() {
    // Test the happy path
    let cmd = Command::MyNewCommand {
        required_arg: "test_value".to_string(),
        optional_arg: Some(42),
        items: vec!["item1".to_string(), "item2".to_string()],
    };

    let result = cmd.execute();

    match result {
        CommandResult::Success(value) => {
            // Verify the response structure
            assert_eq!(value.get("status").unwrap(), "completed");
            assert!(value.get("data").is_some());
            assert_eq!(value.get("items_processed").unwrap(), 2);
        }
        CommandResult::Error(e) => panic!("Expected success, got error: {}", e),
    }
}

#[test]
fn test_command_my_new_command_error() {
    // Test error conditions
    let cmd = Command::MyNewCommand {
        required_arg: "".to_string(), // Empty should cause error
        optional_arg: None,
        items: vec![],
    };

    let result = cmd.execute();

    assert!(result.is_error(), "Expected error for empty required_arg");
}

#[test]
fn test_command_my_new_command_serialization() {
    // Test JSON serialization/deserialization
    let cmd = Command::MyNewCommand {
        required_arg: "test".to_string(),
        optional_arg: Some(10),
        items: vec!["a".to_string()],
    };

    let json = serde_json::to_string(&cmd).unwrap();
    assert!(json.contains("my_new_command"));
    assert!(json.contains("test"));

    let deserialized: Command = serde_json::from_str(&json).unwrap();
    assert_eq!(cmd, deserialized);
}

#[test]
fn test_command_my_new_command_name() {
    let cmd = Command::my_new_command("test");
    assert_eq!(cmd.name(), "my_new_command");
}
```

### Test Categories to Cover

For each command, write tests for:

1. **Success case**: Normal operation with valid inputs
2. **Error cases**: Invalid inputs, missing files, permission errors
3. **Edge cases**: Empty inputs, large inputs, special characters
4. **Serialization**: JSON round-trip (serialize then deserialize)
5. **Name method**: Verify `name()` returns the correct string

### Running Tests

```bash
# Run all tests
cargo test

# Run specific test
cargo test test_command_my_new_command

# Run with verbose output
cargo test -- --nocapture

# Run only library tests
cargo test --lib
```

---

## Project Structure

```
src/
├── lib.rs              # Library entry point with public exports
├── main.rs             # Demo binary
├── types/
│   ├── mod.rs          # Module exports
│   ├── task.rs         # Command enum, Task struct, DTOs
│   └── tests.rs        # Unit tests for commands
├── queue/
│   ├── mod.rs          # Module exports
│   └── task_queue.rs   # Thread-safe TaskQueue implementation
├── agent/
│   ├── mod.rs          # Module exports
│   └── polling.rs      # PollingConfig and Agent implementation
├── utils/
│   ├── mod.rs          # Module exports
│   └── file_utils.rs   # File system utilities
└── bin/
    ├── server.rs       # HTTP server binary
    └── agent.rs        # Polling agent binary
```

## Dependencies

| Crate | Purpose |
|-------|---------|
| tokio | Async runtime |
| actix-web | HTTP server framework |
| reqwest | HTTP client for polling |
| serde | Serialization/deserialization |
| serde_json | JSON support |
| uuid | Task ID generation |
| chrono | Timestamps |
| env_logger | Logging |
| tempfile | Testing (dev-dependency) |

## Configuration

### Environment Variables

| Variable | Default | Description |
|----------|---------|-------------|
| `RUST_LOG` | `info` | Log level (trace, debug, info, warn, error) |

### PollingConfig

```rust
let config = PollingConfig {
    server_url: "http://127.0.0.1:42068".to_string(),
    poll_interval: Duration::from_secs(5),
};
```

## Security Considerations

- `ShellExec` command is disabled by default for security
- File operations are subject to OS-level permissions
- No authentication is implemented (add for production use)
- CORS is configured to allow all origins (restrict for production)
