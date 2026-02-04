// ============================================
// RUST: HEAPS, STACKS & CONSTANTS
// ===========================================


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


// NOTE TO RUN GO TO  cd rust-notes  AND RUN: cargo run --bin 01-heaps-and-stacks
// NOTE TO RUN GO TO  cd rust-notes  AND RUN: cargo run --bin 01-heaps-and-stacks
// NOTE TO RUN GO TO  cd rust-notes  AND RUN: cargo run --bin 01-heaps-and-stacks

// CONSTANTS - Global, immutable, must have type annotation
const MY_INTEGER: u8 = 10;

// Alternative syntax (less common):
// static MY_INTEGER: u8 = 10;

fn main() {
    // ----------------------------------------
    // STACK: Fixed-size data lives here
    // ----------------------------------------
    let x: u8 = 50;
    println!("x is {}", x);

    // ----------------------------------------
    // HEAP: Variable-size data lives here
    // ----------------------------------------

    // Vec<T> stores data on the heap (can grow/shrink)
    let mut arr: Vec<u8> = vec![1, 2, 3, 4, 5];
    arr.push(10);
    println!("vec is {:?}", arr);

    // Slice: a reference on the stack pointing to heap data
    let arr_2 = &arr[0..3];
    println!("arr_2 {:?}", arr_2);

        // 💊 THE MOVE: A vector that holds POINTERS, not values.
    // We are essentially making two new sticky notes on the Stack.
    let scattered_refs: Vec<&u8> = vec![&arr[1], &arr[4]];

    println!("Pointers: {:p}, {:p}", scattered_refs[0], scattered_refs[1]);
    println!("Values:   {}, {}", scattered_refs[0], scattered_refs[1]);

    // ----------------------------------------
    // STRINGS: Also heap-allocated
    // ----------------------------------------

    let mut s: String = String::from("Henry Munoz ");

    // push_str: add a string slice (double quotes)
    s.push_str("is the goat 🐐");

    // push: add a single character (single quotes)
    s.push('!');

    println!("{}", s);

    // String slice: reference on stack pointing to heap data
    let s_2 = &s[0..5];
    println!("s_2 {:?}", s_2);

    // ----------------------------------------
    // GLOBAL CONSTANT
    // ----------------------------------------


    
    println!("MY_INTEGER is {:?}", MY_INTEGER);
}

// ============================================
// KEY TAKEAWAYS:
// ============================================
//
// STACK (fast, fixed-size):
//   - Primitives: u8, i32, f64, bool, char
//   - References/pointers
//   - Fixed-size arrays: [u8; 5]
//
// HEAP (flexible, variable-size):
//   - String (growable text)
//   - Vec<T> (growable arrays)
//   - Box<T>, Rc<T>, etc.
//
// SLICES (&[T], &str):
//   - References (on stack) pointing to data (on heap or stack)
//   - Borrow data without taking ownership
// ============================================


