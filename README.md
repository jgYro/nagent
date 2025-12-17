# nagent

A distributed task execution system consisting of an HTTP server and polling agent written in Rust.

## Architecture

The system comprises two main components:
- **Server**: HTTP API for task queue management
- **Agent**: Polling client that executes commands from the task queue

## Project Structure

```
src/bin/
├── server.rs      # Task queue server
├── agent.rs       # Polling agent
└── utils/         # Utility functions
    ├── mod.rs
    └── file_utils.rs
```

## API Endpoints

The server listens on `127.0.0.1:42068` and provides:

- `POST /tasks/create` - Create a new task
- `POST /tasks/delete` - Delete a task by ID
- `POST /tasks/clear` - Clear all tasks from queue
- `GET /tasks/poll/` - Retrieve queued tasks

## Running the System

Start the server:
```bash
cargo run --bin server
```

Start the agent:
```bash
cargo run --bin agent
```

## Contributing

### Adding Commands

1. Add command handling logic to the match statement in `src/bin/agent.rs:53`
2. Implement utility functions in `src/bin/utils/` directory
3. Export new utilities through `src/bin/utils/mod.rs`

### Command Structure

Commands follow this JSON structure:
```json
{
  "command": "command_name",
  "parameters": {
    "key": "value"
  }
}
```

Currently supported commands:
- `list_dirs` - List directories (optional path parameter)

## Dependencies

- tokio - Async runtime
- actix-web - HTTP server framework
- reqwest - HTTP client
- serde - Serialization/deserialization
- uuid - Task ID generation
- env_logger - Logging

## Configuration

Set log level via environment variable:
```bash
RUST_LOG=info cargo run --bin server
```