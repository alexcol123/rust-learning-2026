// =============================================================================
// RUST LEARNING NOTES - rust with AutoGPT
// =============================================================================
// TO RUN: cargo run
// =============================================================================

// =============================================================================
// PART 1: PRIMITIVE TYPES & BASIC OPERATIONS
// =============================================================================
// Rust has several primitive types that form the foundation of all data.
// Understanding these is crucial before moving to more complex structures.

// const OUR_COURSE: &str = "rust with AutoGPT";
//
// fn main() {
//     println!("Welcome to this course: {}!", OUR_COURSE);
//
//     // -------------------------------------------------------------------------
//     // 1.1 MUTATION: VARIABLES & MUTABILITY
//     // -------------------------------------------------------------------------
//     // KEY CONCEPT: In Rust, variables are IMMUTABLE by default.
//     // This is a safety feature - it prevents accidental changes to data.
//     // Use 'mut' keyword to explicitly allow a variable to change.
//     //
//     // WHY THIS MATTERS:
//     // - Prevents bugs from unintended state changes
//     // - Makes code easier to reason about
//     // - Enables compiler optimizations
//
//     let mut z: i32 = 5;      // i32 = 32-bit signed integer (-2B to +2B)
//     print!("z was {}", z);
//
//     z = 10;                   // This only works because of 'mut'
//     println!(", but now z is {}", z);
//
//     // -------------------------------------------------------------------------
//     // 1.2 FLOATING POINT NUMBERS
//     // -------------------------------------------------------------------------
//     // Rust has two floating-point types:
//     // - f32: 32-bit, single precision (faster, less accurate)
//     // - f64: 64-bit, double precision (default, more accurate)
//     //
//     // WHY f64 IS DEFAULT:
//     // On modern CPUs, f64 is roughly the same speed as f32
//     // but provides significantly more precision.
//
//     let freezing_temp: f64 = -2.4;
//     println!("Freezing temperature of water is {}°C", freezing_temp);
//
//     // -------------------------------------------------------------------------
//     // 1.3 BOOLEAN & MODULO OPERATOR
//     // -------------------------------------------------------------------------
//     // bool: Can only be 'true' or 'false' (1 byte in memory)
//     //
//     // MODULO OPERATOR (%):
//     // Returns the REMAINDER after division.
//     // Example: 10 % 4 = 2 (because 10 = 4*2 + 2)
//     //
//     // COMMON USES:
//     // - Check if number is even/odd: n % 2 == 0
//     // - Wrap around (clock math): hour % 12
//     // - Check divisibility: n % 3 == 0
//
//     let is_zero_remainder: bool = 10 % 4 != 0;  // 10 % 4 = 2, and 2 != 0 is TRUE
//     println!(
//         "Is there a remainder when 10 is divided by 4? {}",
//         is_zero_remainder
//     );
//
//     // -------------------------------------------------------------------------
//     // 1.4 CHARACTERS
//     // -------------------------------------------------------------------------
//     // char: A single Unicode character (4 bytes - supports emojis, etc.)
//     //
//     // IMPORTANT SYNTAX:
//     // - Single quotes '' for char: 'z'
//     // - Double quotes "" for strings: "hello"
//
//     let my_char: char = 'z';
//     println!("My character is: {}", my_char);
//
//     // -------------------------------------------------------------------------
//     // 1.5 ARRAYS: FIXED-SIZE COLLECTIONS
//     // -------------------------------------------------------------------------
//     // Arrays have a FIXED size known at compile time.
//     // Syntax: [Type; Size]
//     //
//     // MEMORY LOCATION: STACK
//     // - Stack = fast, automatic cleanup, fixed size
//     // - Heap = slower, manual management, dynamic size
//     //
//     // [0.0; 10] = "Create 10 elements, all initialized to 0.0"
//
//     let my_floats: [f32; 10] = [0.0; 10];
//     println!("my_floats are: {:?}", my_floats);  // {:?} = Debug format
//
//     // -------------------------------------------------------------------------
//     // 1.6 ITERATORS & MAP: TRANSFORMING DATA
//     // -------------------------------------------------------------------------
//     // .map() transforms each element using a closure (anonymous function).
//     //
//     // CLOSURE SYNTAX: |parameter| expression
//     // |n: f32| n + 1.3  means "take n, return n + 1.3"
//     //
//     // This is FUNCTIONAL PROGRAMMING style:
//     // - No mutation of original array
//     // - Creates a new array with transformed values
//
//     let my_floats_new: [f32; 10] = my_floats.map(|n: f32| n + 1.3);
//     println!("my_floats_new are: {:?}", my_floats_new);
//
//     print!("\n");
//     println!(
//         "---------------------------------------------that's all folks {}!",
//         OUR_COURSE
//     );
// }

// =============================================================================
// PART 2: STRINGS & VECTORS (DYNAMIC DATA)
// =============================================================================
// Moving from stack-allocated fixed data to heap-allocated dynamic data.
// This is where Rust's ownership system becomes important.

// const OUR_COURSE: &str = "rust with AutoGPT";
//
// fn main() {
//     // -------------------------------------------------------------------------
//     // 2.1 STRING TYPES: &str vs String
//     // -------------------------------------------------------------------------
//     // Rust has TWO main string types:
//     //
//     // &str (string slice):
//     // - IMMUTABLE reference to string data
//     // - Usually points to data in binary or borrowed from String
//     // - Stored on STACK (just a pointer + length)
//     // - Cheap to pass around
//     //
//     // String:
//     // - OWNED, growable, mutable string
//     // - Data stored on HEAP
//     // - Can be modified (push, pop, etc.)
//     // - Must be explicitly created
//
//     let name: &str = "Alexander";              // String literal -> &str
//     print!("Hello, {}! ", name);
//
//     let dynamic_name: String = String::from("Henry Munoz");  // Create owned String
//     print!("dynamic_name: {}! ", dynamic_name);
//     print!("Memory address: {:p} ", &dynamic_name);  // {:p} = pointer format
//
//     // CONVERSIONS:
//     // &str -> String: use .to_string() or String::from()
//     // String -> &str: use & or .as_str()
//
//     let converted: String = name.to_string();  // &str -> String
//     print!("converted: {}! ", converted);
//
//     // -------------------------------------------------------------------------
//     // 2.2 STRING SLICING
//     // -------------------------------------------------------------------------
//     // You can take a "view" into part of a string.
//     // Syntax: &string[start..end] (end is exclusive)
//     //
//     // WARNING: Indices are BYTE positions, not character positions!
//     // This matters for Unicode (emojis, non-ASCII characters).
//
//     let str_slice: &str = &dynamic_name[0..5];  // "Henry"
//     print!("str_slice: {}! ", str_slice);
//
//     // -------------------------------------------------------------------------
//     // 2.3 VECTORS: DYNAMIC ARRAYS
//     // -------------------------------------------------------------------------
//     // Vec<T>: A growable array stored on the HEAP.
//     //
//     // KEY METHODS:
//     // - Vec::new()  : Create empty vector
//     // - .push(val)  : Add to end
//     // - .pop()      : Remove from end (returns Option<T>)
//     // - .insert(i,v): Insert at index
//     // - .len()      : Get length
//     //
//     // Vec vs Array:
//     // - Array: Fixed size, stack, [T; N]
//     // - Vec:   Dynamic size, heap, Vec<T>
//
//     let mut chars: Vec<char> = Vec::new();
//     chars.push('A');
//     chars.push('l');
//     chars.push('e');
//     chars.insert(3, 'x');  // Insert 'x' at index 3
//     chars.insert(4, 'a');  // Insert 'a' at index 4
//
//     dbg!(&chars);  // Debug print with file:line info
// }

// =============================================================================
// PART 3: DEBUGGING & OWNERSHIP
// =============================================================================
/*
 DIAGNOSTIC TOOLS & OWNERSHIP CONCEPTS
 ==========================================================================
 Tool            Purpose              Details
 ----------      -------              ---------------------
 print!          Output               Silent print, no debug info.
                                      Use {} for Display, {:?} for Debug.

 dbg!            Diagnostic           Shows [file:line] + expression + value.
                                      ALSO returns the value (passthrough).

 & (Reference)   Borrowing            Lets you "look at" data without
                                      taking ownership. Original owner
                                      keeps the data.

 .pop()          Remove last          Returns Option<T> - might be empty!

 .unwrap()       Extract value        Panics if None! Use carefully.
                                      Safer: .unwrap_or(), .expect(), match
 ==========================================================================

 OWNERSHIP RULES (The Big Three):
 1. Each value has exactly ONE owner
 2. When owner goes out of scope, value is dropped
 3. You can have EITHER:
    - One mutable reference (&mut T), OR
    - Any number of immutable references (&T)
    - Never both at the same time!
*/

// fn main() {
//     // -------------------------------------------------------------------------
//     // 3.1 print! vs dbg!
//     // -------------------------------------------------------------------------
//     // print!/println!:
//     // - Just outputs text
//     // - You format everything manually
//     // - Returns () (nothing)
//     //
//     // dbg!:
//     // - Shows file name, line number, expression, AND value
//     // - Returns the value (you can chain it!)
//     // - Great for quick debugging
//     //
//     // Example of dbg! passthrough:
//     // let y = dbg!(chars.len());  // Prints debug info AND assigns to y

//     // -------------------------------------------------------------------------
//     // 3.2 THE vec! MACRO
//     // -------------------------------------------------------------------------
//     // vec![] is a convenient macro to create vectors with initial values.
//     // Much cleaner than multiple .push() calls.
//     //
//     // vec!['H', 'e', 'l', 'l', 'o']  is equivalent to:
//     // let mut v = Vec::new(); v.push('H'); v.push('e'); ...

//     let char_again: Vec<char> = vec!['H', 'e', 'l', 'l', 'o'];
//     dbg!(&char_again);  // & = borrow, so we can use char_again again later

//     // -------------------------------------------------------------------------
//     // 3.3 COLLECTING: Iterator -> Collection
//     // -------------------------------------------------------------------------
//     // .iter() creates an iterator over the elements.
//     // .collect() transforms an iterator back into a collection.
//     //
//     // The type annotation tells Rust what to collect INTO.
//     // chars -> Iterator<char> -> collect() -> String

//     let collected: String = char_again.iter().collect();
//     print!("Collected string is: {}", collected);
//     dbg!(&collected);

//     // -------------------------------------------------------------------------
//     // 3.4 FOR LOOPS & OWNERSHIP
//     // -------------------------------------------------------------------------
//     // 'for c in char_again' MOVES ownership into the loop.
//     // After this loop, char_again is no longer usable!
//     //
//     // Alternatives to preserve ownership:
//     // - for c in &char_again     (borrow, c is &char)
//     // - for c in char_again.iter() (same as above)
//     // - for c in &mut char_again (mutable borrow)

//     for c in char_again {
//         print!("{}", c);
//         if c == 'o' {
//             print!(" (Nurse)");
//         }
//     }

//     // NOTE: char_again is now MOVED and cannot be used here!
//     // Uncomment below to see compiler error:
//     // dbg!(&char_again);  // ERROR: value borrowed after move

//     println!();  // Newline at the end
// }

// =============================================================================
// QUICK REFERENCE CHEAT SHEET
// =============================================================================
/*
 TYPES:
 i8, i16, i32, i64, i128    Signed integers
 u8, u16, u32, u64, u128    Unsigned integers
 f32, f64                   Floating point
 bool                       true/false
 char                       Single Unicode character (4 bytes)
 &str                       String slice (borrowed)
 String                     Owned string (heap)
 [T; N]                     Array of N elements
 Vec<T>                     Dynamic vector

 PRINT FORMATS:
 {}     Display (human readable)
 {:?}   Debug (programmer readable)
 {:#?}  Pretty debug (formatted)
 {:p}   Pointer address
 {:b}   Binary
 {:x}   Hexadecimal

 COMMON PATTERNS:
 let x = 5;           Immutable binding
 let mut x = 5;       Mutable binding
 &x                   Immutable borrow
 &mut x               Mutable borrow
 x.clone()            Deep copy (if Clone trait)
 *x                   Dereference
*/

// =============================================================================
// PART 4: CLOSURES
// =============================================================================
/*
 CLOSURES: Anonymous Functions That Capture Their Environment
 ==========================================================================
 A closure is like a function, but with superpowers:
 - Can be stored in variables
 - Can be passed to other functions
 - Can CAPTURE variables from their surrounding scope

 SYNTAX COMPARISON:
 Function:  fn add_five(n: i32) -> i32 { n + 5 }
 Closure:   |n: i32| n + 5

 CLOSURE SYNTAX BREAKDOWN:
 |parameters| expression      <- Single expression (implicit return)
 |parameters| { statements }  <- Multiple statements (needs explicit return)

 TYPE INFERENCE:
 Closures can often infer types, so these are equivalent:
 |n: i32| -> i32 { n + 5 }   <- Fully annotated
 |n: i32| n + 5              <- Inferred return type
 |n| n + 5                   <- Fully inferred (if usage makes types clear)
 ==========================================================================
*/

// fn main() {
//     // -------------------------------------------------------------------------
//     // 4.1 BASIC CLOSURE: SIMPLE TRANSFORMATION
//     // -------------------------------------------------------------------------
//     // This closure takes a number and adds 5 to it.
//     // It's stored in a variable and can be called like a function.
//     //
//     // WHY USE CLOSURES OVER FUNCTIONS?
//     // - Inline logic without defining a separate function
//     // - Can capture variables from surrounding scope
//     // - Perfect for passing to .map(), .filter(), .for_each(), etc.

//     let num: i32 = 10;
//     let add_five = |n: i32| n + 5;
//     let result = add_five(num);
//     println!("Result of adding five: {}", result);  // Output: 15

//     // -------------------------------------------------------------------------
//     // 4.2 CLOSURES THAT CAPTURE ENVIRONMENT
//     // -------------------------------------------------------------------------
//     // Unlike functions, closures can "see" and use variables from outside.
//     // This is called "capturing" the environment.
//     //
//     // THREE WAYS TO CAPTURE:
//     // 1. By reference (&T)      - borrows the value (default for reads)
//     // 2. By mutable ref (&mut T) - borrows mutably (default for mutations)
//     // 3. By value (T)           - takes ownership (use 'move' keyword)

//     let multiplier = 3;
//     let multiply = |n: i32| n * multiplier;  // 'multiplier' is captured by reference
//     println!("10 * {} = {}", multiplier, multiply(10));  // Output: 10 * 3 = 30

//     // -------------------------------------------------------------------------
//     // 4.3 CLOSURES WITH MULTIPLE STATEMENTS
//     // -------------------------------------------------------------------------
//     // Use curly braces {} for multi-line closures.
//     // You need explicit 'return' or the last expression is returned.

//     let describe_number = |n: i32| {
//         if n > 0 {
//             "positive"
//         } else if n < 0 {
//             "negative"
//         } else {
//             "zero"
//         }
//     };
//     println!("The number {} is {}", num, describe_number(num));

//     // -------------------------------------------------------------------------
//     // 4.4 CLOSURES WITH ITERATORS (Common Pattern)
//     // -------------------------------------------------------------------------
//     // Closures shine when used with iterator methods like:
//     // .map()     - transform each element
//     // .filter()  - keep elements that pass a test
//     // .for_each() - do something with each element
//     // .fold()    - accumulate into a single value

//     let numbers = vec![1, 2, 3, 4, 5];

//     // .map() transforms: multiply each by 2
//     let doubled: Vec<i32> = numbers.iter().map(|n| n * 2).collect();
//     println!("Doubled: {:?}", doubled);  // [2, 4, 6, 8, 10]

//     // .filter() keeps only what passes the test
//     let evens: Vec<&i32> = numbers.iter().filter(|n| *n % 2 == 0).collect();
//     println!("Evens: {:?}", evens);  // [2, 4]

//     // .for_each() performs an action on each (no return value)
//     print!("Numbers: ");
//     numbers.iter().for_each(|n| print!("{} ", n));
//     println!();
// }

fn main() {
    // Number literals
    println!("Big number is {}", 1_000_000);
    println!("hex is {}", 0xff);
    println!("octal is {}", 0o77);
    println!("binary is {}", 0b1111_0000);
    print!("Bytes 'A' is {}", b'A');

    // raw string literals
    let text: &str = r#"{\"message\": \"Hello, World!\"}"#;
    println!("\n{}", text);
}
