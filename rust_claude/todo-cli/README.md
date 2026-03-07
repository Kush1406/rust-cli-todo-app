# todo-cli

A simple CLI todo application written in Rust.

## Installation

1. Clone the repository:
   ```
   git clone <repo-url>
   cd todo-cli
   ```
2. Build the project:
   ```
   cargo build --release
   ```

## Usage

Add a task:

```
todo add "Buy groceries"
```

List tasks:

```
todo list
```

Complete a task:

```
todo complete <id>
```

Delete a task:

```
todo delete <id>
```

Tasks are stored in `~/.todo.json`.

## License

MIT
