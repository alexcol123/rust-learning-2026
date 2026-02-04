// -------------------------------------------------------------------------
// 📑 THE ARCHITECT'S MEMORY MANIFESTO
// -------------------------------------------------------------------------
//
// 💊 1. WHAT IS THE STACK? (The High-Speed Pile)
// --------------------------------------------------
// Think of a stack of plates in Zion’s cafeteria.
// - The Rule: You can only add a plate to the top, and you can only take a 
//   plate from the top (LIFO: Last-In, First-Out).
// - The Catch: To put a plate on the stack, the machine must know the 
//   exact size of that plate before the simulation even starts (at Compile Time).
// - The "Why": Because it’s so organized, the CPU doesn't have to "search" 
//   for a spot. It just drops the data on top. It is the fastest memory in the Matrix.
//
// 💊 2. WHAT IS THE HEAP? (The Vast Warehouse)
// --------------------------------------------------
// Think of a massive, infinite warehouse.
// - The Rule: When you have data that might grow (like a chat message 
//   or a list of Agents), you ask the Warehouse Manager (the OS) for space.
// - The Process: The Manager finds an empty spot big enough, marks it 
//   as yours, and gives you an Address (a Pointer).
// - The "Why": You use the heap when you don't know the size of the data 
//   yet, or when that data needs to live longer than the function that created it.
//
// -------------------------------------------------------------------------

// NOTE TO RUN GO TO  cd rust-notes  AND RUN: 
// cargo run --bin 02-more-on-heaps-and-stacks

// [STATIC DATA SEGMENT]
// Baked into the binary. Lives as long as the simulation.
const MSG_CONST: &str = "hello_constant";

fn main() {
    // ---------------------------------------------------------------------
    // 1. THE STACK (Fixed Primitives)
    // ---------------------------------------------------------------------
    // This is an integer. Its size is known (4 bytes).
    // It is dropped directly on THE STACK. Speed: Maximum.
    let x = 42; 

    // ---------------------------------------------------------------------
    // 2. THE HEAP + THE STACK (Dynamic String)
    // ---------------------------------------------------------------------
    // 's' is a String.
    // - THE STACK: Holds the pointer (address), length, and capacity.
    // - THE HEAP: Holds the actual text "Hello, world!".
    // We use the HEAP because we might want to push more text to this string.
    let s: String = String::from("Hello, world!");

    // ---------------------------------------------------------------------
    // 3. THE SLICE (Stack Pointer to Heap)
    // ---------------------------------------------------------------------
    // 's_2' is a reference. 
    // - THE STACK: Holds the address of the heap data owned by 's'.
    // It is just a window into the warehouse.
    let s_2: &str = &s;

    // ---------------------------------------------------------------------
    // 4. THE LITERAL (Stack Pointer to Binary)
    // ---------------------------------------------------------------------
    // 'msg' is a pointer on the STACK.
    // "hello2" is hard-coded into the BINARY (not the heap).
    let msg: &str = "hello2"; 

    // ---------------------------------------------------------------------
    // 5. THE ALLOCATION (Moving data to the Warehouse)
    // ---------------------------------------------------------------------
    // We take a static literal and force the OS to find space in THE HEAP.
    let msg_string: String = "hello3".to_string();

    println!("Stack Value x: {}", x);
    println!("Stack Pointer s_2: {}", s_2);
    println!("Heap Managed msg_string: {}", msg_string);
    println!("Binary Static MSG_CONST: {}", MSG_CONST);
}

// =========================================================================
// 💡 PORTFOLIO "MOFO" TIP (ARCHITECT'S LAW):
// =========================================================================
// "I optimize system performance by strategically balancing **Stack** and 
// **Heap** allocations. By utilizing **Stack-based primitives** for 
// deterministic data and **Heap-based structures** for dynamic scaling, 
// I ensure memory efficiency. My mastery of **Rust's Ownership model** 
// allows for zero-cost abstractions, ensuring that pointers on the 
// Stack maintain the integrity of data in the Heap without the 
// latency of a garbage collector."
// =========================================================================