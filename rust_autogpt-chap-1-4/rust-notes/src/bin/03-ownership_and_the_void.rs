// 🛑 THE DANGLE PARADOX (Why the first function fails)
// -------------------------------------------------------------------------
// fn make_string_dangle() -> &str {
//    let s = String::from("dangle"); // 1. 's' is created in the Heap.
//    let r = &s;                     // 2. 'r' is a window looking at 's'.
//    r                               // 3. ERROR: 's' dies at the end of this function!
// }                                  // 4. You are trying to return a window to a 
//                                    //    house that was just demolished. 

// ✅ THE ARCHITECT'S MOVE (Returning the Source)
fn make_string_not_dangle() -> String {
   let s = String::from("not-dangle");
   s // We hand the "Ownership Key" back to the caller. The data survives!
}

fn main() {
    // ---------------------------------------------------------------------
    // 1. THE STACK COPY (The Simple Truth)
    // ---------------------------------------------------------------------
    // 'i32' is a fixed size. It lives entirely on THE STACK.
    // When you assign x to y, the Matrix just makes a copy.
    let x: i32 = 50;
    let y: i32 = x; 

    println!("x: {}, y: {}", x, y); // Both exist. They are independent.

    // ---------------------------------------------------------------------
    // 2. THE MOVE (The Transfer of Power)
    // ---------------------------------------------------------------------
    let s: String = String::from("Hello");
    let t: String = s; // THE MOVE: Ownership of the HEAP data moves to 't'.

    // println!("{}", s); // ❌ ERROR: 's' is now a ghost. It has no data.
    println!("{}", t);    // ✅ 't' is the new King of that memory.

    // ---------------------------------------------------------------------
    // 3. THE CLONE (The Resource Tax)
    // ---------------------------------------------------------------------
    let s_orig = String::from("CloneMe");
    let t_copy = s_orig.clone(); // We duplicate the HEAP.
    
    // Now we have TWO "CloneMe" strings in the Warehouse. This is slow.
    println!("orig: {}, copy: {}", s_orig, t_copy);

    // ---------------------------------------------------------------------
    // 4. THE BORROW (The Observation)
    // ---------------------------------------------------------------------
    let s_ref = String::from("BorrowMe");
    let t_ref: &String = &s_ref; // We create a reference (a window).

    // 's_ref' still owns the data. 't_ref' is just looking.
    println!("Owner: {}, Viewer: {}", s_ref, t_ref);

    // ---------------------------------------------------------------------
    // 5. ESCAPING THE VOID
    // ---------------------------------------------------------------------
    // We receive ownership from a function.
    let s_from_func = make_string_not_dangle();
    println!("Surviving String: {}", s_from_func);
}