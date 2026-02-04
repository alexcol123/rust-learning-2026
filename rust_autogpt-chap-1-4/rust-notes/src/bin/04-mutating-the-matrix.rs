/* 
 📚 STAGE 97: THE LAW OF EXCLUSIVE ACCESS
 =========================================================================
 The Rule        The Permission       The "Red Pill" Reality
 ----------      -------              ---------------------
 &T              READ ONLY            You have a window. You can see, but 
                                      the world is frozen for you.

 &mut T          READ & WRITE         You have the brush. You can paint, 
                                      but no one else can even look.
 =========================================================================
*/

fn change_string(text: &mut String) {
    text.push('?')
}

fn main() {
    // ===================================
    // ---- 1: THE OBSERVER GLITCH
    // ===================================
    let mut s: String = String::from("does work");

    // WILL NOT WORK ====================
    // If you use a non-mutable reference on a mutable var, 
    // you cannot update the value from the owner while the observer is active.
    let t: &String = &s; 

    // s.push('!'); // ❌ THIS LINE BREAKS THE SIMULATION
    
    // will work: you can see value of s after you update the reference
    // (If 't' isn't used below, the Matrix releases the lock)
    println!("{}", s);

    // // will not work: you can not see value of t after you update the reference
    // // because 's.push' would have changed the floor while 't' was standing on it.
    // println!("{}", t); 


    // ===================================
    // ---- 2: THE CREATOR'S POWER
    // ===================================
    // WILL WORK ====================
    // If you use a mutable reference, then you can update the value from t.
    // The Master Key (t) has total control.
    
    let mut s_2: String = String::from("does work");
    let t_2: &mut String = &mut s_2;
    t_2.push('!'); 

    // Works because the Master Key (t_2) was the one who did the work.
    println!("{}", s_2); 


    // ===================================
    // ---- 3: DELEGATING REALITY
    // ===================================
    // Here we pass the Master Key into a sub-program (function).
    
    let mut s_3: String = String::from("does work");
    let t_3: &mut String = &mut s_3;

    // We send the key to the 'change_string' factory
    change_string(t_3);

    // Works: 't_3' still holds the reference
    println!("t_3: {}", t_3);

    // Works: Once 't_3' is done, the owner 's_3' is free to be used again.
    println!("s_3: {}", s_3);
}

/* 
 🧠 THE ARCHITECT'S DEBRIEF:
 =========================================================================
 Scenario 1: Why did 't' stop working? 
 Because 's' is the Owner. If 's' changes the data, 't' (the window) 
 would be looking at a lie. Rust prevents this "Dirty Read."

 Scenario 2: Why did 't_2' work? 
 Because you explicitly gave 't_2' the Master Key (&mut). Rust knows 
 that while 't_2' is working, 's_2' is forbidden from touching the data.

 Scenario 3: The scope of the lock.
 The Matrix is smart (Non-Lexical Lifetimes). The lock on the data ends 
 the very last time the reference (t_3) is used.
 =========================================================================
*/

// -- =========================================================================
// -- 💡 PORTFOLIO "MOFO" TIP (ARCHITECT'S LAW):
// -- =========================================================================
// -- "I utilize **Rust’s Memory Safety invariants** to prevent **Data Races** 
// -- and **Pointer Aliasing** at compile-time. By strictly managing 
// -- **Shared Immutable References (&)** versus **Exclusive Mutable 
// -- References (&mut)**, I ensure that the application state remains 
// -- deterministic. I architect systems where the 'Writer' has absolute 
// -- sovereignty, preventing the side-effect glitches common in managed 
// -- languages like JavaScript or Python."
// -- =========================================================================