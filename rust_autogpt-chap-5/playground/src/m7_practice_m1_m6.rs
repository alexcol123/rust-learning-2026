#![allow(dead_code)]
// ============================================================================
// M7: PRACTICE PROJECT - SIMPLE TASK MANAGER
// ============================================================================
// Run: cargo test m7_practice -- --nocapture
//
// This mini-project combines everything from m1-m6:
//   - Enums (m1): TaskStatus, TaskPriority
//   - Structs (m2): Task, TaskManager
//   - Traits (m3): Displayable trait
//   - Polymorphism (m4): Generic print function
//   - Lifetimes (m5): References in functions
//   - Pattern Matching (m6): Throughout the code
//
// Study this code to see how all concepts work together!
// ============================================================================

// ============================================================================
// 👁️ WHAT ARE WE BUILDING? (Visual Sample)
// ============================================================================
//
//   After running this code, this is what exists in memory:
//
//   TaskManager
//   ┌─────────────────────────────────────────────────────────────────────┐
//   │  next_id: 5                                                        │
//   │                                                                     │
//   │  tasks: Vec<Task>                                                   │
//   │  ┌─────────────────────────────────────────────────────────────┐   │
//   │  │                                                             │   │
//   │  │  ┌─────────────────────────────────────────────────────┐   │   │
//   │  │  │ Task                                                 │   │   │
//   │  │  │   id: 1                                              │   │   │
//   │  │  │   title: "Learn Rust enums"                          │   │   │
//   │  │  │   status: TaskStatus::Done                           │   │   │
//   │  │  │   priority: TaskPriority::High                       │   │   │
//   │  │  └─────────────────────────────────────────────────────┘   │   │
//   │  │                                                             │   │
//   │  │  ┌─────────────────────────────────────────────────────┐   │   │
//   │  │  │ Task                                                 │   │   │
//   │  │  │   id: 2                                              │   │   │
//   │  │  │   title: "Practice structs"                          │   │   │
//   │  │  │   status: TaskStatus::InProgress                     │   │   │
//   │  │  │   priority: TaskPriority::Medium                     │   │   │
//   │  │  └─────────────────────────────────────────────────────┘   │   │
//   │  │                                                             │   │
//   │  │  ┌─────────────────────────────────────────────────────┐   │   │
//   │  │  │ Task                                                 │   │   │
//   │  │  │   id: 3                                              │   │   │
//   │  │  │   title: "Master traits"                             │   │   │
//   │  │  │   status: TaskStatus::Todo                           │   │   │
//   │  │  │   priority: TaskPriority::High                       │   │   │
//   │  │  └─────────────────────────────────────────────────────┘   │   │
//   │  │                                                             │   │
//   │  └─────────────────────────────────────────────────────────────┘   │
//   └─────────────────────────────────────────────────────────────────────┘
//
//   When you call: manager.find_task(2)
//   ┌─────────────────────────────────────────────────────────────────────┐
//   │                                                                     │
//   │   find_task(2) searches the Vec...                                  │
//   │                                                                     │
//   │   Task 1: id=1  ← not 2, skip                                       │
//   │   Task 2: id=2  ← MATCH! Return Some(&Task)                         │
//   │                                                                     │
//   │   Result: Some(&Task { id: 2, title: "Practice structs", ... })     │
//   │                                                                     │
//   └─────────────────────────────────────────────────────────────────────┘
//
//   When you call: manager.find_task(99)
//   ┌─────────────────────────────────────────────────────────────────────┐
//   │                                                                     │
//   │   find_task(99) searches the Vec...                                 │
//   │                                                                     │
//   │   Task 1: id=1  ← not 99, skip                                      │
//   │   Task 2: id=2  ← not 99, skip                                      │
//   │   Task 3: id=3  ← not 99, skip                                      │
//   │   (end of list)                                                     │
//   │                                                                     │
//   │   Result: None  (no task with id 99 exists)                         │
//   │                                                                     │
//   └─────────────────────────────────────────────────────────────────────┘
//
// ============================================================================

// ============================================================================
// STEP 1: ENUMS (from m1)
// ============================================================================
// Define the possible states and priorities for tasks

//   ┌───────────┬────────────────────────────────────────┐
//   │ Signature │                Meaning                 │
//   ├───────────┼────────────────────────────────────────┤
//   │ &self     │ Borrows, read-only access              │
//   ├───────────┼────────────────────────────────────────┤
//   │ &mut self │ Borrows, can modify                    │
//   ├───────────┼────────────────────────────────────────┤
//   │ self      │ Takes ownership, consumes the instance │
//   └───────────┴────────────────────────────────────────┘

//   Matrix analogy (The Construct / Training Program)
//   ┌───────────┬─────────────────────────────────────────────────────────┐
//   │ Signature │                  Matrix analogy                         │
//   ├───────────┼─────────────────────────────────────────────────────────┤
//   │ &self     │ Tank SHOWS Neo the program — Neo observes, can't change │
//   ├───────────┼─────────────────────────────────────────────────────────┤
//   │ &mut self │ Tank UPLOADS to Neo — Neo's mind is modified, returned  │
//   ├───────────┼─────────────────────────────────────────────────────────┤
//   │ self      │ Neo BECOMES the program — "I know Kung Fu" (consumed)   │
//   └───────────┴─────────────────────────────────────────────────────────┘

#[derive(Debug, Clone, PartialEq)]
enum TaskStatus {
    Todo,
    InProgress,
    Done,
    Cancelled,
}

#[derive(Debug, Clone, PartialEq)]
enum TaskPriority {
    Low,
    Medium,
    High,
}

// ╔═══════════════════════════════════════════════════════════════════════════╗
// ║  🧪 CHECK YOUR WORK - STEP 1                                              ║
// ║                                                                           ║
// ║  Run: cargo test m7_practice -- --nocapture                               ║
// ║                                                                           ║
// ║  You should see tasks with statuses: Todo, InProgress, Done               ║
// ║  The enums let us model EXACT states - no invalid values possible!        ║
// ╚═══════════════════════════════════════════════════════════════════════════╝

// ============================================================================
// STEP 2: STRUCTS (from m2)
// ============================================================================
// Define our Task and TaskManager structs

#[derive(Debug, Clone)]
struct Task {
    id: u32,
    title: String,
    status: TaskStatus,
    priority: TaskPriority,
}

impl Task {
    // Constructor
    fn new(id: u32, title: &str, priority: TaskPriority) -> Self {
        Self {
            id,
            title: title.to_string(),
            status: TaskStatus::Todo,
            priority,
        }
    }

    // Method to update status
    fn set_status(&mut self, status: TaskStatus) {
        self.status = status;
    }

    // Check if task is complete
    fn is_complete(&self) -> bool {
        // PATTERN MATCHING (m6)
        matches!(self.status, TaskStatus::Done | TaskStatus::Cancelled)
    }
}

// Task Manager holds a list of tasks
struct TaskManager {
    tasks: Vec<Task>,
    next_id: u32,
}

// Vec::new() is how you create an empty vector (dynamic array) in Rust.

//   The :: Syntax

//   Vec::new()
//   │    │
//   │    └── Function name (new)
//   └─────── Type name (Vec)

//   :: means "access something inside" — here we're calling the new function that belongs to Vec.

// Task  setup  Explained

//   The Setup

//   struct TaskManager {
//       tasks: Vec<Task>,   // List of all tasks
//       next_id: u32,       // Counter: "what ID to give next task"
//   }

//   impl TaskManager {
//       fn new() -> Self {
//           Self {
//               tasks: Vec::new(),
//               next_id: 1,         // Start at 1
//           }
//       }
//   }

//   When you create a TaskManager, next_id starts at 1.

//   What add_task Does (Line by Line)

//   fn add_task(&mut self, title: &str, priority: TaskPriority) -> u32 {
//   //          ^^^^^^^^^
//   //          We need to MODIFY TaskManager (add task, increment id)

//       let task = Task::new(self.next_id, title, priority);
//       //                   ^^^^^^^^^^^^
//       //                   Use current next_id (1 for first task)

//       let id = task.id;
//       //       ^^^^^^^
//       //       Save the id before we lose ownership of task

//       self.tasks.push(task);
//       //              ^^^^
//       //              task MOVES into the vector (we can't use it after)

//       self.next_id += 1;
//       //           ^^^^
//       //           Increment for next task (now 2)

//       id
//       // Return the id we saved earlier
//   }

impl TaskManager {
    fn new() -> Self {
        Self {
            tasks: Vec::new(),
            next_id: 1,
        }
    }

    fn add_task(&mut self, title: &str, priority: TaskPriority) -> u32 {
        let task = Task::new(self.next_id, title, priority);
        let id = task.id;
        self.tasks.push(task);
        self.next_id += 1;
        id
    }

    // =========================================================================
    // OPTION EXPLAINED - "The Oracle's Prophecy"
    // =========================================================================
    //
    //   In JavaScript:  find() returns the item or undefined (runtime surprise!)
    //   In Rust:        find() returns Option<T> (compiler forces you to handle both)
    //
    // =========================================================================
    //   THE TWO REALITIES
    // =========================================================================
    //
    //   Option<&Task> = "I might find a Task, or I might not"
    //
    //   ┌─────────────────────────────────┬─────────────────────────────────┐
    //   │           Some(&Task)           │              None               │
    //   ├─────────────────────────────────┼─────────────────────────────────┤
    //   │                                 │                                 │
    //   │   ┌─────────────────────────┐   │                                 │
    //   │   │ &Task                   │   │          (empty)                │
    //   │   │   id: 2                 │   │                                 │
    //   │   │   title: "Practice..."  │   │     "Task not found"            │
    //   │   └─────────────────────────┘   │                                 │
    //   │                                 │                                 │
    //   │   "We found The One"            │   "The apartment was empty"     │
    //   │                                 │                                 │
    //   └─────────────────────────────────┴─────────────────────────────────┘
    //
    // =========================================================================
    //   CREATING vs USING
    // =========================================================================
    //
    //   CREATING (when you write the function):
    //   ┌──────────────────────────────────────────────────────────────────┐
    //   │  fn find_task(&self, id: u32) -> Option<&Task>                   │
    //   │                                  ^^^^^^^^^^^^^^                  │
    //   │                                  "I return Option"               │
    //   │                                  "Maybe I'll find it, maybe not" │
    //   └──────────────────────────────────────────────────────────────────┘
    //
    //   USING (when you call the function):
    //   ┌──────────────────────────────────────────────────────────────────┐
    //   │  match manager.find_task(2) {                                    │
    //   │      Some(task) => println!("{}", task.title),  // Found it!     │
    //   │      None => println!("Not found"),             // Handle empty  │
    //   │  }                                                               │
    //   │        ^^^^        ^^^^                                          │
    //   │        "I check Some or None when I USE it"                      │
    //   └──────────────────────────────────────────────────────────────────┘
    //
    // =========================================================================
    //   REAL EXAMPLE WITH OUR TASK MANAGER
    // =========================================================================
    //
    //   // Our TaskManager has these tasks:
    //   // tasks: [
    //   //   Task { id: 1, title: "Learn Rust enums" },
    //   //   Task { id: 2, title: "Practice structs" },
    //   //   Task { id: 3, title: "Master traits" },
    //   // ]
    //
    //   manager.find_task(2)   →  Some(&Task { id: 2, title: "Practice..." })
    //   manager.find_task(99)  →  None
    //
    //   // The compiler FORCES you to handle both:
    //   match manager.find_task(2) {
    //       Some(task) => {
    //           // task is &Task - you can use it!
    //           println!("Found: {}", task.title);  // "Practice structs"
    //       }
    //       None => {
    //           // This code runs if task doesn't exist
    //           println!("Task not found");
    //       }
    //   }
    //
    // =========================================================================
    //   QUICK REFERENCE
    // =========================================================================
    //
    //   Option<T> is like a box that MIGHT contain something:
    //
    //   ┌─────────────┐         ┌─────────────┐
    //   │ Some(task)  │         │    None     │
    //   │ ┌─────────┐ │         │             │
    //   │ │  Task   │ │         │   (empty)   │
    //   │ └─────────┘ │         │             │
    //   └─────────────┘         └─────────────┘
    //      Box with Task           Empty box
    //
    //   - Define with: Option<T>
    //   - Use with:    Some(value) or None
    //
    //   "Option is the prophecy. Some and None are the two possible futures."
    //
    // =========================================================================

    // LIFETIMES (m5): Return a reference to a task
    fn find_task(&self, id: u32) -> Option<&Task> {
        self.tasks.iter().find(|t| t.id == id)
    }

    // LIFETIMES (m5): Return a mutable reference
    fn find_task_mut(&mut self, id: u32) -> Option<&mut Task> {
        self.tasks.iter_mut().find(|t| t.id == id)
    }


    // Result explained

//       Result: Success or Failure (with details)                                                                                                              
                                                                                                                                                         
//   enum Result<T, E> {                                                                                                                                    
//       Ok(T),    // "Mission successful, here's the data"    
//       Err(E),   // "Mission failed, here's what went wrong"
//   }

//   Option vs Result

//   ┌─────────────────────────────────────────────────────────────────────┐
//   │                                                                     │
//   │   Option<T>                      Result<T, E>                       │
//   │   ─────────                      ───────────                        │
//   │   Some(value) / None             Ok(value) / Err(error)             │
//   │                                                                     │
//   │   "Did I find it?"               "Did it work?"                     │
//   │   "Maybe something, maybe not"   "Success or failure"               │
//   │                                                                     │
//   │   Use when: searching            Use when: operation can fail       │
//   │                                                                     │
//   └─────────────────────────────────────────────────────────────────────┘

//   Your Code Explained

//   fn update_status(&mut self, id: u32, status: TaskStatus) -> Result<(), String>
//   //                                                          ^^^^^^^^^^^^^^^
//   //                                                          │       │
//   //                                                          │       └── E: Error type (String message)
//   //                                                          └── T: Success type (() means "nothing to return")

//   // Result<(), String> means:
//   //   Ok(())     → "It worked! Nothing to return."
//   //   Err(msg)   → "It failed! Here's why: msg"

//   The Flow

//   update_status(id: 2, status: Done)
//                 │
//                 ▼
//       ┌─────────────────────┐
//       │  find_task_mut(2)   │
//       └──────────┬──────────┘
//                  │
//          ┌───────┴───────┐
//          ▼               ▼
//      Some(task)        None
//          │               │
//          ▼               ▼
//    ┌───────────┐   ┌─────────────────────────┐
//    │ Update it │   │ Can't update what       │
//    │ Return Ok │   │ doesn't exist!          │
//    └───────────┘   │ Return Err("not found") │
//          │         └─────────────────────────┘
//          ▼               ▼
//       Ok(())      Err("Task 2 not found")

//   Why () in Result<(), String>?

//   // () is the "unit type" - means "nothing" or "void"

//   Result<(), String>
//   //     ^^
//   //     "On success, I have nothing to give you"
//   //     "I just did the thing. That's it."

//   // Compare:
//   Result<Task, String>   // On success, returns a Task
//   Result<u32, String>    // On success, returns a number
//   Result<(), String>     // On success, returns nothing (just "done")

//   How You Use It

//   // The caller MUST handle both outcomes:

//   match manager.update_status(1, TaskStatus::Done) {
//       Ok(()) => println!("Task updated!"),           // Success path
//       Err(e) => println!("Failed: {}", e),           // Error path
//   }

//   // Or with if let:
//   if let Err(e) = manager.update_status(99, TaskStatus::Done) {
//       println!("Error: {}", e);  // "Task 99 not found"
//   }

//   Matrix Analogy

//   ┌─────────────────────────────────────────────────────────────────────┐
//   │                                                                     │
//   │   Result<(), String> is like Neo trying to save Morpheus:           │
//   │                                                                     │
//   │   Ok(())              →  "He's out. Mission complete."              │
//   │   Err("building...")  →  "Failed. Agents got him. Here's why."      │
//   │                                                                     │
//   │   The Operator (you) MUST handle both outcomes.                     │
//   │   You can't pretend the mission always succeeds.                    │
//   │                                                                     │
//   └─────────────────────────────────────────────────────────────────────┘

//   Quick Reference

//   Option<T>        →  "Maybe I have a T"         →  Some(T) / None
//   Result<T, E>     →  "I succeeded or failed"    →  Ok(T) / Err(E)
//   Result<(), E>    →  "I did it or failed"       →  Ok(()) / Err(E)

//   "Option asks: 'Is he The One?' Result asks: 'Did the mission succeed?'"

    fn update_status(&mut self, id: u32, status: TaskStatus) -> Result<(), String> {

//   ┌─────────────────────────────────────────────────────────────────────┐                                                                                
//   │                                                                     │
//   │   Result<(), String>                                                │
//   │           │    │                                                    │
//   │           │    └── If shit goes wrong, tell me WHY (String message) │
//   │           │                                                         │
//   │           └── If success, return NOTHING (just do the damn thing)   │
//   │                                                                     │
//   └─────────────────────────────────────────────────────────────────────┘
        //
        // PATTERN MATCHING (m6) with Option
        match self.find_task_mut(id) {
            Some(task) => {
                task.set_status(status);
                Ok(())
            }
            None => Err(format!("Task {} not found", id)),
        }
    }

    fn get_tasks_by_status(&self, status: &TaskStatus) -> Vec<&Task> {
        self.tasks.iter().filter(|t| &t.status == status).collect()
    }

    fn get_stats(&self) -> (usize, usize, usize) {
        let todo = self
            .tasks
            .iter()
            .filter(|t| t.status == TaskStatus::Todo)
            .count();
        let in_progress = self
            .tasks
            .iter()
            .filter(|t| t.status == TaskStatus::InProgress)
            .count();
        let done = self
            .tasks
            .iter()
            .filter(|t| t.status == TaskStatus::Done)
            .count();
        (todo, in_progress, done)
    }
}

// ╔═══════════════════════════════════════════════════════════════════════════╗
// ║  🧪 CHECK YOUR WORK - STEP 2                                              ║
// ║                                                                           ║
// ║  Run: cargo test m7_practice -- --nocapture                               ║
// ║                                                                           ║
// ║  You should see:                                                          ║
// ║    📝 Adding tasks...                                                     ║
// ║    🔴 [ ] #1: Learn Rust enums                                            ║
// ║    🟡 [ ] #2: Practice structs                                            ║
// ║                                                                           ║
// ║  The structs (Task, TaskManager) hold our data.                           ║
// ║  The impl blocks give them behavior (methods).                            ║
// ╚═══════════════════════════════════════════════════════════════════════════╝

// ============================================================================
// STEP 3: TRAITS (from m3)
// ============================================================================
// Define a trait for displayable items

trait Displayable {
    fn display(&self) -> String;
}

// Implement trait for Task
impl Displayable for Task {
    fn display(&self) -> String {
        // PATTERN MATCHING (m6) for priority emoji
        let priority_icon = match self.priority {
            TaskPriority::Low => "🟢",
            TaskPriority::Medium => "🟡",
            TaskPriority::High => "🔴",
        };

        // PATTERN MATCHING (m6) for status
        let status_text = match self.status {
            TaskStatus::Todo => "[ ]",
            TaskStatus::InProgress => "[~]",
            TaskStatus::Done => "[✓]",
            TaskStatus::Cancelled => "[X]",
        };

        format!(
            "{} {} #{}: {}",
            priority_icon, status_text, self.id, self.title
        )
    }
}

// Implement trait for TaskManager
impl Displayable for TaskManager {
    fn display(&self) -> String {
        let (todo, in_progress, done) = self.get_stats();
        format!(
            "📋 Task Manager: {} todo, {} in progress, {} done",
            todo, in_progress, done
        )
    }
}

// ╔═══════════════════════════════════════════════════════════════════════════╗
// ║  🧪 CHECK YOUR WORK - STEP 3                                              ║
// ║                                                                           ║
// ║  Run: cargo test m7_practice -- --nocapture                               ║
// ║                                                                           ║
// ║  You should see formatted output like:                                    ║
// ║    🔴 [ ] #1: Learn Rust enums    ← Task.display() worked!                ║
// ║    📋 Task Manager: 2 todo, 1 in progress, 1 done                         ║
// ║                                                                           ║
// ║  Both Task AND TaskManager implement Displayable trait.                   ║
// ║  Same trait, different implementations!                                   ║
// ╚═══════════════════════════════════════════════════════════════════════════╝

// ============================================================================
// STEP 4: POLYMORPHISM (from m4)
// ============================================================================
// Generic function that works with ANY Displayable type

fn print_item<T: Displayable>(item: &T) {
    println!("{}", item.display());
}

fn print_all<T: Displayable>(items: &[T]) {
    for item in items {
        println!("{}", item.display());
    }
}

// ╔═══════════════════════════════════════════════════════════════════════════╗
// ║  🧪 CHECK YOUR WORK - STEP 4                                              ║
// ║                                                                           ║
// ║  Run: cargo test m7_practice -- --nocapture                               ║
// ║                                                                           ║
// ║  Notice how print_item() and print_all() work with BOTH:                  ║
// ║    print_all(&manager.tasks);  ← prints Tasks                             ║
// ║    print_item(&manager);       ← prints TaskManager                       ║
// ║                                                                           ║
// ║  ONE function, MANY types. That's polymorphism!                           ║
// ║  "The spoon doesn't care if you're Neo or Trinity. It bends the same."    ║
// ╚═══════════════════════════════════════════════════════════════════════════╝

// ============================================================================
// STEP 5: LIFETIMES (from m5)
// ============================================================================
// Function that returns a reference with explicit lifetime
//
// ┌─────────────────────────────────────────────────────────────────────────┐
// │  LIFETIME EXPLAINED: get_highest_priority_task<'a>                      │
// └─────────────────────────────────────────────────────────────────────────┘
//
//   fn get_highest_priority_task<'a>(tasks: &'a [Task]) -> Option<&'a Task>
//                              ^^^        ^^^                     ^^^
//                               │          │                       │
//                               │          │                       └── Output lives as long as 'a
//                               │          └── Input reference lives for 'a
//                               └── Declare lifetime 'a
//
// ┌─────────────────────────────────────────────────────────────────────────┐
// │  SIMPLE VERSION: "Keep the data ALIVE until I'm done using it"          │
// └─────────────────────────────────────────────────────────────────────────┘
//
//   fn get_highest<'a>(tasks: &'a [Task]) -> Option<&'a Task>
//   //             ^^         ^^                    ^^
//   //             │          │                     │
//   //             └──────────┴─────────────────────┘
//   //                        │
//   //          "All these live together. When tasks dies,
//   //           the returned reference dies too."
//
//   tasks ──────────────────────────────────┐
//     │                                     │
//     │  [Task1, Task2, Task3]              │ 'a = "stay alive"
//     │       │                             │
//     │       └── I return &Task2           │
//     │              │                      │
//     │              └── still pointing ────┘
//     │                   to Task2
//     │
//   If tasks dies, &Task2 points to NOTHING (bad!)
//   'a prevents that.
//
// ┌─────────────────────────────────────────────────────────────────────────┐
// │  WITHOUT LIFETIMES (what could go wrong):                               │
// └─────────────────────────────────────────────────────────────────────────┘
//
//   fn broken() -> &Task {
//       let tasks = vec![task1, task2];  // tasks created
//       let highest = find_highest(&tasks);
//       return highest;  // ❌ tasks dies here, highest points to garbage!
//   }
//
// ┌─────────────────────────────────────────────────────────────────────────┐
// │  WITH LIFETIMES (compiler protects you):                                │
// └─────────────────────────────────────────────────────────────────────────┘
//
//   fn works<'a>(tasks: &'a [Task]) -> &'a Task {
//       // Compiler says: "tasks must live as long as the return value"
//       // If you try to return a reference to dead data, I'll stop you.
//   }
//
//   "The lifetime is the red pill's promise:
//    'Stay in the real world long enough to see the truth.'"
//
//   WHAT IS 'a?
//   -----------
//   'a is a "lifetime parameter" - it's a PROMISE to the compiler:
//   "The returned reference will NOT outlive the input reference"
//
//   WHY DO WE NEED IT?
//   ------------------
//   We're returning a REFERENCE (&Task), not a copy.
//   The compiler needs to know: "How long is this reference valid?"
//
//   Answer: As long as the input (tasks) exists!
//
//   VISUAL:
//   ┌─────────────────────────────────────────────────────────────────────┐
//   │                                                                     │
//   │   let tasks = vec![task1, task2, task3];  // tasks created here     │
//   │         │                                                           │
//   │         │ 'a starts ─────────────────────┐                          │
//   │         ▼                                │                          │
//   │   let highest = get_highest_priority_task(&tasks);                  │
//   │         │                                │                          │
//   │         │   highest is &Task             │ Both valid for 'a        │
//   │         │   pointing INTO tasks         │                          │
//   │         ▼                                │                          │
//   │   println!("{}", highest.title);  // OK! │                          │
//   │                                          │                          │
//   │   // tasks dropped here                  │                          │
//   │         │ 'a ends ───────────────────────┘                          │
//   │         ▼                                                           │
//   │   // highest is now INVALID (can't use it)                          │
//   │                                                                     │
//   └─────────────────────────────────────────────────────────────────────┘
//
//   WHAT THE FUNCTION DOES:
//   -----------------------
//   1. Takes a slice of Tasks
//   2. Finds the one with highest priority (High=2, Medium=1, Low=0)
//   3. Returns a REFERENCE to that task (or None if empty)
//
//   tasks.iter()              // Loop through tasks
//       .max_by(|a, b| ...)   // Find maximum by comparing priorities
//
//   The closure converts priority to numbers for comparison:
//     High   → 2 (highest)
//     Medium → 1
//     Low    → 0 (lowest)
//
// ============================================================================

fn get_highest_priority_task<'a>(tasks: &'a [Task]) -> Option<&'a Task> {
    tasks.iter().max_by(|a, b| {
        let priority_value = |p: &TaskPriority| match p {
            TaskPriority::High => 2,
            TaskPriority::Medium => 1,
            TaskPriority::Low => 0,
        };
        priority_value(&a.priority).cmp(&priority_value(&b.priority))
    })
}

// ╔═══════════════════════════════════════════════════════════════════════════╗
// ║  🧪 CHECK YOUR WORK - STEP 5                                              ║
// ║                                                                           ║
// ║  Run: cargo test m7_practice -- --nocapture                               ║
// ║                                                                           ║
// ║  You should see:                                                          ║
// ║    ⚡ Highest priority task:                                              ║
// ║      🔴 [✓] #1: Learn Rust enums   ← Found the High priority task!        ║
// ║                                                                           ║
// ║  The function returns a REFERENCE to a task, not a copy.                  ║
// ║  Lifetimes ensure the reference stays valid.                              ║
// ║  "The Oracle shows you the future, but you must stay to see it."          ║
// ╚═══════════════════════════════════════════════════════════════════════════╝

// ╔═══════════════════════════════════════════════════════════════════════════╗
// ║                                                                           ║
// ║   🎯 FINAL TEST - SEE EVERYTHING IN ACTION!                               ║
// ║                                                                           ║
// ║   Run this command NOW:                                                   ║
// ║                                                                           ║
// ║   ┌─────────────────────────────────────────────────────────────────┐     ║
// ║   │                                                                 │     ║
// ║   │   cargo test m7_practice -- --nocapture                         │     ║
// ║   │                                                                 │     ║
// ║   └─────────────────────────────────────────────────────────────────┘     ║
// ║                                                                           ║
// ║   You should see the full Task Manager demo:                              ║
// ║   - Tasks being created (STRUCTS)                                         ║
// ║   - Tasks being displayed (TRAITS)                                        ║
// ║   - Status updates with Ok/Err (RESULT)                                   ║
// ║   - Finding tasks with Some/None (OPTION)                                 ║
// ║   - Highest priority with lifetimes (LIFETIMES)                           ║
// ║   - Everything printed with one function (POLYMORPHISM)                   ║
// ║                                                                           ║
// ║   "You've taken your first steps into a larger world." - Morpheus         ║
// ║                                                                           ║
// ╚═══════════════════════════════════════════════════════════════════════════╝

// ============================================================================
// TESTS - See everything in action!
// ============================================================================

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn full_workflow() {
        println!("\n🚀 TASK MANAGER DEMO\n");
        println!("==========================================\n");

        // Create task manager
        let mut manager = TaskManager::new();

        // Add some tasks
        println!("📝 Adding tasks...\n");
        let id1 = manager.add_task("Learn Rust enums", TaskPriority::High);
        let id2 = manager.add_task("Practice structs", TaskPriority::Medium);
        let id3 = manager.add_task("Master traits", TaskPriority::High);
        let _id4 = manager.add_task("Understand lifetimes", TaskPriority::Low);

        // Display all tasks using POLYMORPHISM
        println!("📋 All Tasks:");
        print_all(&manager.tasks);

        // Display manager stats using POLYMORPHISM (same function!)
        println!();
        print_item(&manager);

        // Update some statuses using RESULT pattern matching
        println!("\n🔄 Updating tasks...\n");

        match manager.update_status(id1, TaskStatus::Done) {
            Ok(()) => println!("✓ Task {} marked as done", id1),
            Err(e) => println!("✗ Error: {}", e),
        }

        match manager.update_status(id2, TaskStatus::InProgress) {
            Ok(()) => println!("✓ Task {} marked as in progress", id2),
            Err(e) => println!("✗ Error: {}", e),
        }

        // Try updating non-existent task
        match manager.update_status(999, TaskStatus::Done) {
            Ok(()) => println!("✓ Task updated"),
            Err(e) => println!("✗ Error: {}", e),
        }

        // Display updated tasks
        println!("\n📋 Updated Tasks:");
        print_all(&manager.tasks);

        // Find specific task using OPTION pattern matching
        println!("\n🔍 Finding task #{}...", id3);
        if let Some(task) = manager.find_task(id3) {
            println!("Found: {}", task.display());
        }

        // Get tasks by status
        println!("\n📌 Todo tasks:");
        let todo_tasks = manager.get_tasks_by_status(&TaskStatus::Todo);
        for task in todo_tasks {
            println!("  {}", task.display());
        }

        // Use LIFETIME function to get highest priority
        println!("\n⚡ Highest priority task:");
        if let Some(task) = get_highest_priority_task(&manager.tasks) {
            println!("  {}", task.display());
        }

        // Final stats
        println!("\n==========================================");
        print_item(&manager);
        println!("==========================================\n");

        // Assertions
        assert_eq!(manager.tasks.len(), 4);
        assert!(manager.find_task(id1).unwrap().is_complete());
    }
}

// ============================================================================
// SUMMARY: What we used from each module
// ============================================================================
//
// m1 (Enums):
//   - TaskStatus: Todo, InProgress, Done, Cancelled
//   - TaskPriority: Low, Medium, High
//
// m2 (Structs):
//   - Task struct with fields and methods
//   - TaskManager struct with Vec<Task>
//   - impl blocks with constructors and methods
//
// m3 (Traits):
//   - Displayable trait with display() method
//   - Implemented for both Task and TaskManager
//
// m4 (Polymorphism):
//   - print_item<T: Displayable>() works with any displayable type
//   - print_all<T: Displayable>() works with slices of displayable items
//
// m5 (Lifetimes):
//   - find_task() returns Option<&Task>
//   - get_highest_priority_task<'a>() with explicit lifetime
//
// m6 (Pattern Matching):
//   - match on TaskStatus for icons
//   - match on TaskPriority for display
//   - match on Option<Task> for finding
//   - match on Result for error handling
//   - if let for quick checks
//
// ============================================================================
