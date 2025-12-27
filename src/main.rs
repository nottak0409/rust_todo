use std::env;
use std::fs;
use std::io;
use serde::{Serialize, Deserialize};
use serde_json;

#[derive(Serialize, Deserialize, Debug)]
struct Todo {
    id: usize,
    task: String,
    completed: bool,
}

#[derive(Serialize, Deserialize, Debug)]
struct TodoList {
    todos: Vec<Todo>,
    next_id: usize,
}

impl TodoList {
    fn new() -> Self {
        TodoList {
            todos: Vec::new(),
            next_id: 1,
        }
    }

    fn add_todo(&mut self, task: String) {
        let todo = Todo {
            id: self.next_id,
            task,
            completed: false,
        };
        self.todos.push(todo);
        self.next_id += 1;
    }

    fn remove_todo(&mut self, id: usize) -> Result<(), String> {
        let index = self.todos.iter().position(|t| t.id == id)
            .ok_or_else(|| format!("TODO with id {} not found", id))?;
        self.todos.remove(index);
        Ok(())
    }

    fn complete_todo(&mut self, id: usize) -> Result<(), String> {
        let todo = self.todos.iter_mut().find(|t| t.id == id)
            .ok_or_else(|| format!("TODO with id {} not found", id))?;
        todo.completed = true;
        Ok(())
    }

    fn list_todos(&self) {
        if self.todos.is_empty() {
            println!("No todos found.");
            return;
        }

        println!("\n📋 TODO List:");
        println!("────────────────────────────────────────");
        for todo in &self.todos {
            let status = if todo.completed { "✅" } else { "⬜" };
            println!("{} [{}] {}", status, todo.id, todo.task);
        }
        println!("────────────────────────────────────────\n");
    }
}

fn load_todos() -> io::Result<TodoList> {
    let path = "todos.json";
    if !std::path::Path::new(path).exists() {
        return Ok(TodoList::new());
    }
    let contents = fs::read_to_string(path)?;
    let todos = serde_json::from_str(&contents)?;
    Ok(todos)
}

fn save_todos(todos: &TodoList) -> io::Result<()> {
    let json = serde_json::to_string_pretty(todos)?;
    fs::write("todos.json", json)?;
    Ok(())
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    let mut todos = load_todos().unwrap_or_else(|_| TodoList::new());

    if args.len() < 2 {
        println!("Usage:");
        println!("  cargo run -- list                   - List all todos");
        println!("  cargo run -- add \"Task description\" - Add a new todo");
        println!("  cargo run -- remove <id>            - Remove a todo");
        println!("  cargo run -- complete <id>          - Mark todo as completed");
        return;
    }

    match args[1].as_str() {
        "list" => {
            todos.list_todos();
        },
        "add" => {
            if args.len() < 3 {
                eprintln!("Please provide a task description");
                return;
            }
            let task = args[2..].join(" ");
            todos.add_todo(task.clone());
            if let Err(e) = save_todos(&todos) {
                eprintln!("Failed to save todos: {}", e);
            } else {
                println!("✅ Added: \"{}\"", task);
            }
        },
        "remove" => {
            if args.len() < 3 {
                eprintln!("Please provide a todo ID");
                return;
            }
            match args[2].parse::<usize>() {
                Ok(id) => {
                    match todos.remove_todo(id) {
                        Ok(_) => {
                            if let Err(e) = save_todos(&todos) {
                                eprintln!("Failed to save todos: {}", e);
                            } else {
                                println!("🗑️  Removed todo #{}", id);
                            }
                        },
                        Err(e) => eprintln!("Error: {}", e),
                    }
                },
                Err(_) => eprintln!("Invalid ID format"),
            }
        },
        "complete" => {
            if args.len() < 3 {
                eprintln!("Please provide a todo ID");
                return;
            }
            match args[2].parse::<usize>() {
                Ok(id) => {
                    match todos.complete_todo(id) {
                        Ok(_) => {
                            if let Err(e) = save_todos(&todos) {
                                eprintln!("Failed to save todos: {}", e);
                            } else {
                                println!("✅ Completed todo #{}", id);
                            }
                        },
                        Err(e) => eprintln!("Error: {}", e),
                    }
                },
                Err(_) => eprintln!("Invalid ID format"),
            }
        },
        _ => {
            eprintln!("Unknown command: {}", args[1]);
        }
    }
}
