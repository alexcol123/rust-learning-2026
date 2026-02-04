// ============================================================================
// RUST LIFETIMES - COMPREHENSIVE LEARNING GUIDE
// ============================================================================
// Reference: https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html
//
// WHAT ARE LIFETIMES?
// -------------------
// Lifetimes are Rust's way of ensuring that references are ALWAYS VALID.
// Every reference in Rust has a "lifetime" - the scope for which that
// reference is valid.
//
// WHY DO WE NEED LIFETIMES?
// -------------------------
// To prevent "dangling references" - references that point to memory
// that has been freed or gone out of scope.
//
// KEY CONCEPT: A reference cannot outlive the data it refers to!
//
// LIFETIME SYNTAX:
// ----------------
// - Lifetimes use an apostrophe followed by a name: 'a, 'b, 'static
// - 'a is pronounced "lifetime a" (by convention, we use short lowercase names)
// - 'static is a special lifetime meaning "lives for entire program"
//
// LIFETIME ANNOTATIONS DON'T CHANGE HOW LONG VALUES LIVE!
// They only describe the relationships between lifetimes of multiple references.
// ============================================================================

#[allow(dead_code, unused_variables)]

// ============================================================================
// EXAMPLE 0: THE CLASSIC DANGLING REFERENCE PROBLEM
// ============================================================================
// This example shows WHY Rust needs lifetimes - to prevent dangling references.
//
// VISUALIZATION OF SCOPES:
//
//     fn example_0() {
//         let r;                  // ---------+-- 'a (r's lifetime)
//                                 //          |
//         {                       //          |
//             let x = 5;          // -+-- 'b  |  (x's lifetime - SHORTER!)
//             r = &x;             //  |       |  <- r now points to x
//         }                       // -+       |  <- x is DROPPED here! r is now DANGLING!
//                                 //          |
//         println!("r: {r}");     //          |  <- COMPILE ERROR: x doesn't exist anymore!
//     }                           // ---------+
//
// THE PROBLEM: 'b (x's lifetime) is SHORTER than 'a (r's lifetime)
// r tries to use x after x has been dropped = DANGLING REFERENCE!
// ============================================================================
// fn exmple_0() {
//     let r; // ---------+-- 'a
//     //          |
//     {
//         //          |
//         let x = 5; // -+-- 'b  |
//         r = &x; //  |       |
//     } // -+       |
//     //          |
//     println!("r: {r}"); //          |
// } // ---------+

// ============================================================================
// EXAMPLE 0 FIX: EXTEND THE LIFETIME
// ============================================================================
// THE FIX: Remove the inner scope so x lives as long as r needs it.
//
// Now both r and x have the same lifetime scope:
//
//     fn example_0_fix() {
//         let r;                  // -+-- both r and x now share
//         let x = 5;              //  |   the same lifetime scope
//         r = &x;                 //  |
//         println!("r: {r}");     //  |   <- x is still alive here!
//     }                           // -+   <- both dropped here, no problem!
//
// RULE: The data being referenced must live AT LEAST as long as the reference.
// ============================================================================
fn example_0_fix() {
    let r;

    let x = 5;
    r = &x;

    println!("r: {r}");
}

// ============================================================================
// EXAMPLE 1: RETURNING VALUES (NO LIFETIME ANNOTATIONS NEEDED)
// ============================================================================
// When you RETURN A VALUE (not a reference), you don't need lifetime annotations!
//
// WHY? Because ownership is transferred - the value is MOVED or COPIED.
// The returned value is completely independent of the input references.
//
// Here's what happens:
//   1. We pass references &alice_age and &bob_age
//   2. Function compares them using > (which dereferences automatically)
//   3. Function returns *compare_1 or *compare_2 (DEREFERENCED - actual i32 VALUE)
//   4. This VALUE is COPIED into highest_age (i32 implements Copy trait)
//
// NO DANGLING REFERENCE POSSIBLE because we return the actual data, not a reference!
// ============================================================================
#[allow(dead_code, unused_variables)]
fn example_1() {
    // Allocate space in memory
    let highest_age: i32; // This will hold a VALUE, not a reference
    // Initialize vars
    let alice_age: i32 = 20;
    let bob_age: i32 = 20;

    // Returns a COPY of the larger value
    highest_age = largest(&alice_age, &bob_age);

    println!("Highest age is {}", highest_age);

    // Note: No lifetime annotations needed because we return i32, not &i32
    fn largest(compare_1: &i32, compare_2: &i32) -> i32 {
        if compare_1 > compare_2 {
            *compare_1 // Dereference: get the i32 VALUE and return it (copied)
        } else {
            *compare_2 // Dereference: get the i32 VALUE and return it (copied)
        }
    }
}

// ============================================================================
// EXAMPLE 2: RETURNING REFERENCES (LIFETIME ANNOTATIONS REQUIRED!)
// ============================================================================
// When you RETURN A REFERENCE, Rust needs to know: which input's lifetime
// does the output reference share?
//
// THE PROBLEM: Given two input references, which one are we returning?
// The compiler can't figure this out at compile time (it depends on runtime values).
//
// THE SOLUTION: Lifetime annotations tell Rust that ALL these references
// share the same lifetime constraint.
//
// SYNTAX BREAKDOWN:
//   fn largest<'a>(compare_1: &'a i32, compare_2: &'a i32) -> &'a i32
//             ^^^^           ^^^                   ^^^       ^^^
//              |              |                     |         |
//   Declare    |    Input 1 has      Input 2 has      Return value has
//   lifetime   |    lifetime 'a      lifetime 'a      lifetime 'a
//   parameter  |
//
// WHAT THIS MEANS:
// "The returned reference will be valid for as long as BOTH inputs are valid"
// (actually: for the SHORTER of the two input lifetimes)
//
// This allows Rust to ensure the returned reference is always valid!
// ============================================================================
#[allow(dead_code, unused_variables)]
fn example_2() {
    // Allocate space in memory
    let highest_age: &i32; // This will hold a REFERENCE
    // Initialize vars
    let alice_age: i32 = 20;
    let bob_age: i32 = 20;

    // Returns a REFERENCE to one of the inputs
    highest_age = largest(&alice_age, &bob_age);

    println!("Highest age is {}", highest_age);

    // Lifetime annotation: all references share lifetime 'a
    // Translation: "The return value lives as long as the shortest-lived input"
    fn largest<'a>(compare_1: &'a i32, compare_2: &'a i32) -> &'a i32 {
        if compare_1 > compare_2 {
            compare_1 // Return the reference directly (no dereference)
        } else {
            compare_2 // Return the reference directly (no dereference)
        }
    }
}

// ============================================================================
// EXAMPLE 3: WORKING WITH DIFFERENT SCOPES
// ============================================================================
// This example shows how to work around lifetime limitations when you have
// references with different scopes.
//
// THE SCENARIO:
//   - alice_age lives in the outer scope (longer lifetime)
//   - bob_age lives in the inner scope (shorter lifetime)
//   - We want to use the result AFTER the inner scope ends
//
// THE PROBLEM:
//   - largest() returns &'a i32, where 'a is the SHORTER lifetime (bob_age)
//   - highest_age reference becomes invalid when inner scope ends
//   - We can't use highest_age outside the inner scope!
//
// THE SOLUTION:
//   - DEREFERENCE the result while it's still valid (inside the inner scope)
//   - Store the actual VALUE in new_value (an i32, not &i32)
//   - new_value owns its data - no lifetime dependency!
//
// VISUALIZATION:
//     let alice_age = 20;       // --------+-- 'outer (lives longer)
//     {                         //         |
//         let bob_age = 20;     // --+-- 'inner (lives shorter)
//                               //   |     |
//         highest_age = ...     //   |     |  <- returns &'inner i32
//         new_value = *highest_age;  |     |  <- DEREFERENCE while valid!
//     }                         // --+     |  <- bob_age dropped, highest_age invalid
//                               //         |
//     println!("{}", new_value);//         |  <- new_value is i32, still valid!
//                               // --------+
// ============================================================================
#[allow(dead_code, unused_variables)]
fn example_3() {
    // Allocate space in memory
    let highest_age: &i32;
    let new_value: i32; // KEY: This holds a VALUE, not a reference!
    // Initialize vars
    let alice_age: i32 = 20;

    {
        let bob_age: i32 = 20;

        highest_age = largest(&alice_age, &bob_age);
        // CRITICAL: Dereference INSIDE the scope while bob_age is still alive!
        new_value = *highest_age; // Copy the value out before reference becomes invalid
    }
    // highest_age is now INVALID (bob_age is dropped)
    // But new_value owns its data - it's fine to use!

    println!("Highest age is {}", new_value);

    fn largest<'a>(compare_1: &'a i32, compare_2: &'a i32) -> &'a i32 {
        if compare_1 > compare_2 {
            compare_1
        } else {
            compare_2
        }
    }
}

// ============================================================================
// LIFETIME ELISION RULES (When Rust figures out lifetimes automatically)
// ============================================================================
// Rust has rules that let you OMIT lifetime annotations in common cases:
//
// RULE 1: Each reference parameter gets its own lifetime
//   fn foo(x: &i32, y: &i32) -> fn foo<'a, 'b>(x: &'a i32, y: &'b i32)
//
// RULE 2: If there's exactly ONE input lifetime, it's assigned to all outputs
//   fn foo(x: &i32) -> &i32  -> fn foo<'a>(x: &'a i32) -> &'a i32
//
// RULE 3: If there's &self or &mut self, self's lifetime is assigned to outputs
//   fn method(&self, x: &str) -> &str  (returns lifetime of self)
//
// If Rust can't figure it out from these rules, YOU must add annotations!
// ============================================================================

// ============================================================================
// COMMON LIFETIME PATTERNS
// ============================================================================
//
// PATTERN 1: Same lifetime for all references
//   fn longest<'a>(x: &'a str, y: &'a str) -> &'a str
//   Use when: Return could be either input
//
// PATTERN 2: Different lifetimes when one outlives another
//   fn first<'a, 'b>(x: &'a str, y: &'b str) -> &'a str
//   Use when: Return is always from x, regardless of y
//
// PATTERN 3: 'static lifetime
//   fn get_greeting() -> &'static str { "Hello!" }
//   Use when: Data lives for entire program (string literals, leaked memory)
//
// PATTERN 4: Struct holding references
//   struct Excerpt<'a> {
//       part: &'a str,
//   }
//   Use when: Struct contains references (struct can't outlive referenced data)
// ============================================================================

// ============================================================================
// KEY TAKEAWAYS
// ============================================================================
// 1. Lifetimes prevent dangling references at COMPILE TIME
// 2. Lifetime annotations don't change lifetimes - they describe relationships
// 3. Return a VALUE (not reference) when possible to avoid lifetime complexity
// 4. When returning references, annotate to show which input lifetime applies
// 5. The borrow checker ensures references never outlive their data
// 6. When stuck: dereference to copy values, or restructure to extend lifetimes
// ============================================================================

// ============================================================================
// EXAMPLE 4: COMBINING LIFETIMES WITH GENERICS
// ============================================================================
// This example shows how lifetimes work TOGETHER with generic type parameters.
//
// SYNTAX BREAKDOWN:
//   fn largest<'a, T: PartialOrd>(compare_1: &'a T, compare_2: &'a T) -> &'a T
//             ^^^  ^^^^^^^^^^^^^
//              |        |
//   Lifetime   |   Generic type T that must implement PartialOrd trait
//   parameter  |   (needed for the > comparison operator)
//
// ORDER MATTERS: Lifetimes come BEFORE type parameters in angle brackets
//   <'a, T>  ✓ correct
//   <T, 'a>  ✗ wrong
//
// TURBOFISH SYNTAX:
//   largest::<i32>(&alice_age, &bob_age)
//           ^^^^^^
//   The ::<i32> explicitly tells Rust what type T should be.
//   Often optional - Rust can usually infer the type from arguments.
//
// WHY COMBINE LIFETIMES + GENERICS?
//   - Lifetimes ensure references are valid
//   - Generics allow the function to work with ANY comparable type
//   - Together: a flexible, reusable, AND safe function!
// ============================================================================
#[allow(dead_code, unused_variables)]
fn example_4_generics() {
    // Allocate space in memory
    let highest_age: &i32;
    let new_value: i32; // KEY: This holds a VALUE, not a reference!
    // Initialize vars
    let alice_age: i32 = 20;

    {
        let bob_age: i32 = 20;

        highest_age = largest::<i32>(&alice_age, &bob_age);
        // CRITICAL: Dereference INSIDE the scope while bob_age is still alive!
        new_value = *highest_age; // Copy the value out before reference becomes invalid
    }
    // highest_age is now INVALID (bob_age is dropped)
    // But new_value owns its data - it's fine to use!

    println!("Highest age is {}", new_value);

    fn largest<'a, T: PartialOrd>(compare_1: &'a T, compare_2: &'a T) -> &'a T {
        if compare_1 > compare_2 {
            compare_1
        } else {
            compare_2
        }
    }
}

// ============================================================================
// EXAMPLE 5: STRUCTS WITH LIFETIME PARAMETERS
// ============================================================================
// When a struct holds REFERENCES, it MUST have lifetime parameters!
//
// WHY? The struct cannot outlive the data it references.
// Rust needs to track these relationships to prevent dangling references.
//
// SYNTAX BREAKDOWN:
//   struct Person<'c, 'd> {
//                 ^^^  ^^
//                  |    |
//   Lifetime for   |    Lifetime for points field
//   name field     |
//
//       name: &'c str,      // name reference has lifetime 'c
//       points: &'d f32,    // points reference has lifetime 'd
//   }
//
// TWO DIFFERENT LIFETIMES ('c and 'd):
//   - Allows name and points to have DIFFERENT lifetimes
//   - More flexible: they don't need to come from the same scope
//   - Example: name could be a string literal ('static) while points
//     comes from a local variable (shorter lifetime)
//
// ALTERNATIVE - SAME LIFETIME:
//   struct Person<'a> {
//       name: &'a str,
//       points: &'a f32,
//   }
//   This would require BOTH references to live at least as long as 'a
//   (less flexible, but simpler when data comes from same source)
//
// RULE: A struct instance cannot outlive ANY of its referenced data!
//   If 'c ends → Person must be dropped (can't access name anymore)
//   If 'd ends → Person must be dropped (can't access points anymore)
// ============================================================================
#[allow(dead_code, unused_variables)]
struct Person<'c, 'd> {
    name: &'c str,
    points: &'d f32,
}

// ============================================================================
// EXAMPLE 5: USING STRUCTS WITH LIFETIMES
// ============================================================================
// This example shows:
//   1. Creating struct instances with reference fields
//   2. Accessing reference fields from structs
//   3. How struct lifetimes interact with function lifetimes
//
// NOTICE: "alice" string literal has 'static lifetime (lives forever)
//         but &50.2 is a reference to a temporary (shorter lifetime)
//
// THE NESTED REFERENCE ISSUE:
//   alice.points is already &f32, so &alice.points is &&f32 (double reference)
//   The largest function takes &f32, so we need to pass alice.points directly
//   OR dereference: &(*alice.points) which simplifies to alice.points
//
// WAIT - the code shows &alice.points... how does that work?
//   Rust's "deref coercion" automatically handles this!
//   &&f32 can be coerced to &f32 when needed.
// ============================================================================
#[allow(dead_code, unused_variables)]
fn example_5_with_struct() {
    // Allocate space in memory
    let highest_age: &f32;
    let new_value: f32; // KEY: This holds a VALUE, not a reference!
    // Initialize vars
    let alice: Person = Person {
        name: "alice",
        points: &50.2,
    };

    {
        let bob: Person = Person {
            name: "bob",
            points: &40.5,
        };

        // NOTE: alice.points is already &f32, so we pass it directly
        // (using &alice.points would create &&f32, which also works due to deref coercion)
        highest_age = largest(alice.points, bob.points);
        // CRITICAL: Dereference INSIDE the scope while bob is still alive!
        new_value = *highest_age; // Copy the value out before reference becomes invalid
    }
    // highest_age is now INVALID (bob_age is dropped)
    // But new_value owns its data - it's fine to use!

    println!("Highest age is {}", new_value);

    fn largest<'a>(compare_1: &'a f32, compare_2: &'a f32) -> &'a f32 {
        if compare_1 > compare_2 {
            compare_1
        } else {
            compare_2
        }
    }
}
