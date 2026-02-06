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
// ============================================================================
// TABLE OF CONTENTS
// ============================================================================
//
//   SECTION 1: Enums ................ TaskStatus, TaskPriority
//   SECTION 2: Structs .............. Task struct + methods
//   SECTION 3: TaskManager .......... TaskManager struct + new(), add_task()
//   SECTION 4: TaskManager Methods .. find_task, update_status, get_stats
//   SECTION 5: Traits ............... Displayable trait
//   SECTION 6: Polymorphism ......... Generic print functions
//   SECTION 7: Lifetimes ............ get_highest_priority_task
//   FULL APP TEST ................... Everything together
//
// ============================================================================

// ============================================================================
// WHAT ARE WE BUILDING? (Visual Sample)
// ============================================================================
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
//   │   find_task(2) searches the Vec...                                  │
//   │   Task 1: id=1  ← not 2, skip                                       │
//   │   Task 2: id=2  ← MATCH! Return Some(&Task)                         │
//   │   Result: Some(&Task { id: 2, title: "Practice structs", ... })     │
//   └─────────────────────────────────────────────────────────────────────┘
//
//   When you call: manager.find_task(99)
//   ┌─────────────────────────────────────────────────────────────────────┐
//   │   find_task(99) searches the Vec...                                 │
//   │   Task 1: id=1  ← not 99, skip                                      │
//   │   Task 2: id=2  ← not 99, skip                                      │
//   │   Task 3: id=3  ← not 99, skip                                      │
//   │   (end of list)                                                     │
//   │   Result: None  (no task with id 99 exists)                         │
//   └─────────────────────────────────────────────────────────────────────┘
//
// ============================================================================

// ============================================================================
// QUICK REFERENCE: &self vs &mut self vs self
// ============================================================================
//
//   ┌───────────┬────────────────────────────────────────┐
//   │ Signature │                Meaning                 │
//   ├───────────┼────────────────────────────────────────┤
//   │ &self     │ Borrows, read-only access              │
//   ├───────────┼────────────────────────────────────────┤
//   │ &mut self │ Borrows, can modify                    │
//   ├───────────┼────────────────────────────────────────┤
//   │ self      │ Takes ownership, consumes the instance │
//   └───────────┴────────────────────────────────────────┘
//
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
//
// ============================================================================
// QUICK REFERENCE: String Types
// ============================================================================
//
//   ┌────────────┬──────────┬───────────────────────────────────────────────┐
//   │    Type    │  Lives   │                   Meaning                     │
//   ├────────────┼──────────┼───────────────────────────────────────────────┤
//   │ String     │ Heap     │ OWNED string — you control it, can grow it   │
//   ├────────────┼──────────┼───────────────────────────────────────────────┤
//   │ &str       │ Borrowed │ READ-ONLY view into a string (a slice)       │
//   ├────────────┼──────────┼───────────────────────────────────────────────┤
//   │ &String    │ Borrowed │ Reference to an owned String (rarely needed) │
//   ├────────────┼──────────┼───────────────────────────────────────────────┤
//   │ &mut String│ Borrowed │ Mutable ref to owned String (can modify it)  │
//   └────────────┴──────────┴───────────────────────────────────────────────┘
//
//   Matrix Analogy
//   ┌────────────┬──────────────────────────────────────────────────────────┐
//   │    Type    │                    Matrix analogy                        │
//   ├────────────┼──────────────────────────────────────────────────────────┤
//   │ String     │ The REAL Neo in his body — owns his own mind, can grow  │
//   ├────────────┼──────────────────────────────────────────────────────────┤
//   │ &str       │ A SECURITY CAMERA watching Neo — can see, can't touch   │
//   ├────────────┼──────────────────────────────────────────────────────────┤
//   │ &String    │ A camera watching Neo's pod — same view, extra layer    │
//   ├────────────┼──────────────────────────────────────────────────────────┤
//   │ &mut String│ The Operator's console — can modify Neo's training data │
//   └────────────┴──────────────────────────────────────────────────────────┘
//
// ============================================================================


// ╔═══════════════════════════════════════════════════════════════════════════╗
// ║                                                                          ║
// ║  SECTION 1: ENUMS (from m1)                                              ║
// ║  "The Red Pill and The Blue Pill"                                        ║
// ║                                                                          ║
// ╚═══════════════════════════════════════════════════════════════════════════╝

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
// ║                                                                          ║
// ║  SECTION 2: STRUCTS + TASK METHODS (from m2)                             ║
// ║  "Constructing the Real"                                                 ║
// ║                                                                          ║
// ╚═══════════════════════════════════════════════════════════════════════════╝

#[derive(Debug, Clone)]
struct Task {
    id: u32,
    title: String,
    status: TaskStatus,
    priority: TaskPriority,
}

impl Task {
    // Constructor — fn new() is an Associated Function (no self)
    // Called with :: syntax: Task::new(...)
    fn new(id: u32, title: &str, priority: TaskPriority) -> Self {
        Self {
            id,
            title: title.to_string(),
            status: TaskStatus::Todo,
            priority,
        }
    }

    // Method — &mut self (can modify the task)
    fn set_status(&mut self, status: TaskStatus) {
        self.status = status;
    }

    // Method — &self (read-only check)
    fn is_complete(&self) -> bool {
        // PATTERN MATCHING (m6)
        matches!(self.status, TaskStatus::Done | TaskStatus::Cancelled)
    }
}

//===============================================================
// Test 1: cargo test see_a_task -- --nocapture
//===============================================================
#[cfg(test)]
mod test_new {
    use super::*;
    #[test]
    fn see_a_task() {
        println!(" SEE A TASK ==============");
        let task = Task::new(1, "Free my mind", TaskPriority::High);
        println!("{:?}", task);
        println!("==========================================\n");
    }
}

//===============================================================
// Test 2: cargo test test_set_status -- --nocapture
//===============================================================
#[cfg(test)]
mod test_set_status {
    use super::*;
    #[test]
    fn test_set_status() {
        println!(" SET STATUS ==============");
        let mut task = Task::new(1, "Hack the Matrix", TaskPriority::High);
        println!("Before: {:?}", task.status);

        task.set_status(TaskStatus::InProgress);
        println!("After:  {:?}", task.status);

        task.set_status(TaskStatus::Done);
        println!("Final:  {:?}", task.status);
        println!("==========================================\n");
    }
}

//===============================================================
// Test 3: cargo test test_is_complete -- --nocapture
//===============================================================
#[cfg(test)]
mod test_is_complete {
    use super::*;
    #[test]
    fn test_is_complete() {
        println!(" IS COMPLETE ==============");
        let mut task = Task::new(2, "Find the One", TaskPriority::Medium);

        println!("Todo       → complete? {}", task.is_complete());

        task.set_status(TaskStatus::InProgress);
        println!("InProgress → complete? {}", task.is_complete());

        task.set_status(TaskStatus::Done);
        println!("Done       → complete? {}", task.is_complete());

        task.set_status(TaskStatus::Cancelled);
        println!("Cancelled  → complete? {}", task.is_complete());
        println!("==========================================\n");
    }
}


// ╔═══════════════════════════════════════════════════════════════════════════╗
// ║                                                                          ║
// ║  SECTION 3: TASK MANAGER (from m2)                                       ║
// ║  "Building the Construct"                                                ║
// ║                                                                          ║
// ╚═══════════════════════════════════════════════════════════════════════════╝
//
// --- Vec::new() ---
//
//   Vec::new() creates an empty vector (dynamic array).
//
//   Vec::new()
//   │    │
//   │    └── Function name (new)
//   └─────── Type name (Vec)
//
//   :: means "access something inside" — calling the new function that belongs to Vec.
//
// --- Methods vs Associated Functions ---
//
//   1. Methods — first parameter is self, &self, or &mut self
//      Called with dot notation: manager.find_task(1)
//      Examples: find_task(&self), add_task(&mut self)
//
//   2. Associated Functions — no self parameter
//      Called with :: syntax: TaskManager::new()
//      In other languages these are called "Static Methods"
//
// --- How TaskManager Works ---
//
//   struct TaskManager {
//       tasks: Vec<Task>,   // List of all tasks
//       next_id: u32,       // Counter: "what ID to give next task"
//   }
//
//   impl TaskManager {
//       fn new() -> Self {
//           Self {
//               tasks: Vec::new(),   // Empty list
//               next_id: 1,          // Start at 1
//           }
//       }
//   }
//
// --- What add_task Does (Line by Line) ---
//
//   fn add_task(&mut self, title: &str, priority: TaskPriority) -> u32 {
//   //          ^^^^^^^^^
//   //          We need to MODIFY TaskManager (add task, increment id)
//
//       let task = Task::new(self.next_id, title, priority);
//       //                   ^^^^^^^^^^^^
//       //                   Use current next_id (1 for first task)
//
//       let id = task.id;
//       //       ^^^^^^^
//       //       Save the id before we lose ownership of task
//
//       self.tasks.push(task);
//       //              ^^^^
//       //              task MOVES into the vector (we can't use it after)
//
//       self.next_id += 1;
//       //           ^^^^
//       //           Increment for next task (now 2)
//
//       id
//       // Return the id we saved earlier
//   }
//
// ============================================================================

struct TaskManager {
    tasks: Vec<Task>,
    next_id: u32,
}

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
}

//===============================================================
// Test 4: cargo test test_add_tasks -- --nocapture
//===============================================================
#[cfg(test)]
mod test_add_tasks {
    use super::*;
    #[test]
    fn test_add_tasks() {
        println!(" ADD TASKS TO MANAGER ==============");

        // Create the manager
        let mut manager = TaskManager::new();
        println!("Empty manager → {} tasks", manager.tasks.len());

        // Add task 1
        let id1 = manager.add_task("Learn Rust enums", TaskPriority::High);
        println!("\nAdded task id={} → {:?}", id1, manager.tasks[0]);

        // Add task 2
        let id2 = manager.add_task("Practice structs", TaskPriority::Medium);
        println!("Added task id={} → {:?}", id2, manager.tasks[1]);

        // Add task 3
        let id3 = manager.add_task("Master traits", TaskPriority::Low);
        println!("Added task id={} → {:?}", id3, manager.tasks[2]);

        // See the whole manager
        println!("\nAll {} tasks:", manager.tasks.len());
        for task in &manager.tasks {
            println!(
                "  #{}: {} [{:?}] [{:?}]",
                task.id, task.title, task.priority, task.status
            );
        }

        // next_id auto-incremented
        println!("\nNext id will be: {}", manager.next_id);
        println!("==========================================\n");
    }
}


// ╔═══════════════════════════════════════════════════════════════════════════╗
// ║                                                                          ║
// ║  SECTION 4: TASK MANAGER METHODS — Option & Result                       ║
// ║  "The Oracle's Prophecy"                                                 ║
// ║                                                                          ║
// ╚═══════════════════════════════════════════════════════════════════════════╝
//
// --- Option Explained ---
//
//   In JavaScript:  find() returns the item or undefined (runtime surprise!)
//   In Rust:        find() returns Option<T> (compiler forces you to handle both)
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
//   CREATING (when you write the function):
//   ┌──────────────────────────────────────────────────────────────────┐
//   │  fn find_task(&self, id: u32) -> Option<&Task>                   │
//   │                                  ^^^^^^^^^^^^^^                  │
//   │                                  "Maybe I'll find it, maybe not" │
//   └──────────────────────────────────────────────────────────────────┘
//
//   USING (when you call the function):
//   ┌──────────────────────────────────────────────────────────────────┐
//   │  match manager.find_task(2) {                                    │
//   │      Some(task) => println!("{}", task.title),  // Found it!     │
//   │      None => println!("Not found"),             // Handle empty  │
//   │  }                                                               │
//   └──────────────────────────────────────────────────────────────────┘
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
//   "Option is the prophecy. Some and None are the two possible futures."
//
// --- Result Explained ---
//
//   enum Result<T, E> {
//       Ok(T),    // "Mission successful, here's the data"
//       Err(E),   // "Mission failed, here's what went wrong"
//   }
//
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
//
//   Result<(), String> means:
//     Ok(())     → "It worked! Nothing to return."
//     Err(msg)   → "It failed! Here's why: msg"
//
//   The Flow:
//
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
//
//   Why () in Result<(), String>?
//
//   () is the "unit type" — means "nothing" or "void"
//
//   Result<Task, String>   // On success, returns a Task
//   Result<u32, String>    // On success, returns a number
//   Result<(), String>     // On success, returns nothing (just "done")
//
//   How You Use It:
//
//   match manager.update_status(1, TaskStatus::Done) {
//       Ok(()) => println!("Task updated!"),           // Success path
//       Err(e) => println!("Failed: {}", e),           // Error path
//   }
//
//   // Or with if let:
//   if let Err(e) = manager.update_status(99, TaskStatus::Done) {
//       println!("Error: {}", e);  // "Task 99 not found"
//   }
//
//   Matrix Analogy:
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
//
//   Quick Reference:
//   Option<T>        →  "Maybe I have a T"         →  Some(T) / None
//   Result<T, E>     →  "I succeeded or failed"    →  Ok(T) / Err(E)
//   Result<(), E>    →  "I did it or failed"       →  Ok(()) / Err(E)
//
//   "Option asks: 'Is he The One?' Result asks: 'Did the mission succeed?'"
//
// ============================================================================

impl TaskManager {
    // Return a reference to a task (Option — might not exist)
    fn find_task(&self, id: u32) -> Option<&Task> {
        self.tasks.iter().find(|t| t.id == id)
    }

    // Return a mutable reference to a task
    fn find_task_mut(&mut self, id: u32) -> Option<&mut Task> {
        self.tasks.iter_mut().find(|t| t.id == id)
    }

    // Update status (Result — success or failure with details)
    fn update_status(&mut self, id: u32, status: TaskStatus) -> Result<(), String> {
        //   ┌─────────────────────────────────────────────────────────────────────┐
        //   │   Result<(), String>                                                │
        //   │           │    │                                                    │
        //   │           │    └── If shit goes wrong, tell me WHY (String message) │
        //   │           └── If success, return NOTHING (just do the damn thing)   │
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

//===============================================================
// Test 5: cargo test test_manager_methods -- --nocapture
//===============================================================
#[cfg(test)]
mod test_manager_methods {
    use super::*;
    #[test]
    fn test_manager_methods() {
        println!(" MANAGER METHODS ==============\n");

        // Setup — create manager with 3 tasks
        let mut manager = TaskManager::new();
        manager.add_task("Learn Rust enums", TaskPriority::High);
        manager.add_task("Practice structs", TaskPriority::Medium);
        manager.add_task("Master traits", TaskPriority::Low);

        // --- find_task(&self) → Option<&Task> ---
        println!("--- find_task (Option) ---");
        match manager.find_task(2) {
            Some(task) => println!("  find_task(2)  → Some: #{} {}", task.id, task.title),
            None =>       println!("  find_task(2)  → None"),
        }
        match manager.find_task(99) {
            Some(task) => println!("  find_task(99) → Some: #{} {}", task.id, task.title),
            None =>       println!("  find_task(99) → None"),
        }

        // --- update_status(&mut self) → Result<(), String> ---
        // (uses find_task_mut internally)
        println!("\n--- update_status (Result) ---");
        match manager.update_status(1, TaskStatus::Done) {
            Ok(()) => println!("  update_status(1, Done)    → Ok(())"),
            Err(e) => println!("  update_status(1, Done)    → Err({})", e),
        }
        match manager.update_status(2, TaskStatus::InProgress) {
            Ok(()) => println!("  update_status(2, InProg)  → Ok(())"),
            Err(e) => println!("  update_status(2, InProg)  → Err({})", e),
        }
        match manager.update_status(999, TaskStatus::Done) {
            Ok(()) => println!("  update_status(999, Done)  → Ok(())"),
            Err(e) => println!("  update_status(999, Done)  → Err({})", e),
        }

        // --- get_tasks_by_status(&self) → Vec<&Task> ---
        println!("\n--- get_tasks_by_status ---");
        let todo = manager.get_tasks_by_status(&TaskStatus::Todo);
        println!("  Todo tasks: {}", todo.len());
        for t in &todo {
            println!("    #{}: {}", t.id, t.title);
        }
        let done = manager.get_tasks_by_status(&TaskStatus::Done);
        println!("  Done tasks: {}", done.len());
        for t in &done {
            println!("    #{}: {}", t.id, t.title);
        }

        // --- get_stats(&self) → (usize, usize, usize) ---
        println!("\n--- get_stats ---");
        let (todo, in_progress, done) = manager.get_stats();
        println!("  todo={}, in_progress={}, done={}", todo, in_progress, done);

        println!("==========================================\n");
    }
}


// ╔═══════════════════════════════════════════════════════════════════════════╗
// ║                                                                          ║
// ║  SECTION 5: TRAITS (from m3)                                             ║
// ║  "There Is No Spoon"                                                     ║
// ║                                                                          ║
// ╚═══════════════════════════════════════════════════════════════════════════╝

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

//===============================================================
// Test 6: cargo test test_displayable -- --nocapture
//===============================================================
#[cfg(test)]
mod test_displayable {
    use super::*;
    #[test]
    fn test_displayable() {
        println!(" DISPLAYABLE TRAIT ==============\n");

        // --- Task.display() — different priorities ---
        println!("--- Task.display() by priority ---");
        let high = Task::new(1, "Learn Rust enums", TaskPriority::High);
        let med  = Task::new(2, "Practice structs", TaskPriority::Medium);
        let low  = Task::new(3, "Read the docs", TaskPriority::Low);
        println!("  {}", high.display());
        println!("  {}", med.display());
        println!("  {}", low.display());

        // --- Task.display() — different statuses ---
        println!("\n--- Task.display() by status ---");
        let mut task = Task::new(4, "Master traits", TaskPriority::High);
        println!("  Todo:      {}", task.display());

        task.set_status(TaskStatus::InProgress);
        println!("  InProgress:{}", task.display());

        task.set_status(TaskStatus::Done);
        println!("  Done:      {}", task.display());

        task.set_status(TaskStatus::Cancelled);
        println!("  Cancelled: {}", task.display());

        // --- TaskManager.display() — same trait, different output ---
        println!("\n--- TaskManager.display() ---");
        let mut manager = TaskManager::new();
        manager.add_task("Task A", TaskPriority::High);
        manager.add_task("Task B", TaskPriority::Medium);
        manager.add_task("Task C", TaskPriority::Low);
        manager.update_status(1, TaskStatus::Done).unwrap();
        manager.update_status(2, TaskStatus::InProgress).unwrap();

        println!("  {}", manager.display());

        // --- Same trait, two types ---
        println!("\n--- Same .display() call, different types ---");
        let task_output = Task::new(5, "Proof", TaskPriority::High).display();
        let mgr_output = manager.display();
        println!("  Task:    {}", task_output);
        println!("  Manager: {}", mgr_output);

        println!("==========================================\n");
    }
}


// ╔═══════════════════════════════════════════════════════════════════════════╗
// ║                                                                          ║
// ║  SECTION 6: POLYMORPHISM (from m4)                                       ║
// ║  "Dodge This"                                                            ║
// ║                                                                          ║
// ║  ONE function, MANY types. That's polymorphism!                          ║
// ║  print_all(&manager.tasks)  ← prints Tasks                              ║
// ║  print_item(&manager)       ← prints TaskManager                        ║
// ║  "The spoon doesn't care if you're Neo or Trinity. It bends the same."  ║
// ║                                                                          ║
// ╚═══════════════════════════════════════════════════════════════════════════╝

fn print_item<T: Displayable>(item: &T) {
    println!("{}", item.display());
}

fn print_all<T: Displayable>(items: &[T]) {
    for item in items {
        println!("{}", item.display());
    }
}


// ╔═══════════════════════════════════════════════════════════════════════════╗
// ║                                                                          ║
// ║  SECTION 7: LIFETIMES (from m5)                                          ║
// ║  "Free Your Mind"                                                        ║
// ║                                                                          ║
// ╚═══════════════════════════════════════════════════════════════════════════╝
//
// --- Lifetime Explained: get_highest_priority_task<'a> ---
//
//   fn get_highest_priority_task<'a>(tasks: &'a [Task]) -> Option<&'a Task>
//                              ^^^        ^^^                     ^^^
//                               │          │                       │
//                               │          │                       └── Output lives as long as 'a
//                               │          └── Input reference lives for 'a
//                               └── Declare lifetime 'a
//
// --- Simple Version ---
//
//   "Keep the data ALIVE until I'm done using it"
//
//   fn get_highest<'a>(tasks: &'a [Task]) -> Option<&'a Task>
//   //             ^^         ^^                    ^^
//   //             └──────────┴─────────────────────┘
//   //                        │
//   //          "All these live together. When tasks dies,
//   //           the returned reference dies too."
//
// --- Visual ---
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
// --- Without Lifetimes (what could go wrong) ---
//
//   fn broken() -> &Task {
//       let tasks = vec![task1, task2];  // tasks created
//       let highest = find_highest(&tasks);
//       return highest;  // tasks dies here, highest points to garbage!
//   }
//
// --- With Lifetimes (compiler protects you) ---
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
//   'a is a "lifetime parameter" — a PROMISE to the compiler:
//   "The returned reference will NOT outlive the input reference"
//
//   WHY DO WE NEED IT?
//   We're returning a REFERENCE (&Task), not a copy.
//   The compiler needs to know: "How long is this reference valid?"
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

//===============================================================
// Test 7: cargo test test_highest_priority -- --nocapture
//===============================================================
#[cfg(test)]
mod test_highest_priority {
    use super::*;
    #[test]
    fn test_highest_priority() {
        println!(" HIGHEST PRIORITY (LIFETIMES) ==============\n");

        // --- Mix of priorities — High should win ---
        println!("--- Mixed priorities ---");
        let tasks = vec![
            Task::new(1, "Read docs", TaskPriority::Low),
            Task::new(2, "Practice structs", TaskPriority::Medium),
            Task::new(3, "Learn enums", TaskPriority::High),
        ];
        match get_highest_priority_task(&tasks) {
            Some(task) => println!("  Highest: #{} {} [{:?}]", task.id, task.title, task.priority),
            None =>       println!("  None"),
        }

        // --- All same priority ---
        println!("\n--- All Medium ---");
        let same = vec![
            Task::new(10, "Task A", TaskPriority::Medium),
            Task::new(11, "Task B", TaskPriority::Medium),
        ];
        match get_highest_priority_task(&same) {
            Some(task) => println!("  Highest: #{} {} [{:?}]", task.id, task.title, task.priority),
            None =>       println!("  None"),
        }

        // --- Empty list — should be None ---
        println!("\n--- Empty list ---");
        let empty: Vec<Task> = vec![];
        match get_highest_priority_task(&empty) {
            Some(task) => println!("  Highest: #{} {}", task.id, task.title),
            None =>       println!("  None (no tasks to search)"),
        }

        // --- The lifetime in action ---
        // `highest` is a &Task pointing INTO `tasks2`
        // It stays valid because `tasks2` is still alive here
        println!("\n--- Lifetime proof ---");
        let tasks2 = vec![
            Task::new(20, "Low thing", TaskPriority::Low),
            Task::new(21, "High thing", TaskPriority::High),
        ];
        let highest = get_highest_priority_task(&tasks2);
        // tasks2 still alive → highest is safe to use
        println!("  tasks2 alive → highest = {:?}", highest.unwrap().title);

        println!("==========================================\n");
    }
}


// ╔═══════════════════════════════════════════════════════════════════════════╗
// ║                                                                          ║
// ║  FULL APP TEST — Everything Together                                     ║
// ║  "The One"                                                               ║
// ║                                                                          ║
// ║  cargo test full_workflow -- --nocapture                                  ║
// ║                                                                          ║
// ╚═══════════════════════════════════════════════════════════════════════════╝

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
