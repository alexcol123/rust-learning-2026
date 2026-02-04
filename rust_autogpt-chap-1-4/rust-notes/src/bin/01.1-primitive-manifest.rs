// =========================================================================
// 📚 STAGE 138: THE PRIMITIVE MANIFEST (THE ATOMS OF ZION)
// =========================================================================
/* 
    CATEGORY        TYPE        THE "RED PILL" REALITY
    ----------      -------     ---------------------
    Integers        i32         DEFAULT. Signed (can be negative).
                    u32         Unsigned (Positive only).
    
    Bytes           u8          Smallest unit (0-255). Colors/Files.
    
    Decimals        f64         DEFAULT. Double precision.
    
    Indexing        usize       The "Ruler." Used for Array/Vector indices.
    
    Text (Owner)    String      The Warehouse (Heap). Can grow and shrink.
    
    Text (View)     &str        The Window (Stack). Just a view into data.
*/

// -------------------------------------------------------------------------
// 💊 1. THE INTEGER SCALES
// -------------------------------------------------------------------------
// i = Integer (Signed: -1, 0, 1) | u = Unsigned (0, 1, 2)
// The number (8, 32, 64) is the number of bits in the Matrix.

fn integer_examples() {
    let small_byte: u8 = 255;        // Max capacity for 8 bits
    let standard_num: i32 = -500;    // The default for whole numbers
    let database_id: u64 = 9000000;  // For massive numbers
    let index: usize = 0;            // REQUIRED for arr[index]
}

// -------------------------------------------------------------------------
// 💊 2. THE DECIMAL PRECISION
// -------------------------------------------------------------------------
fn decimal_examples() {
    let pi: f64 = 3.14159265;        // Default. High precision.
    let speed: f32 = 1.2;            // Used in AI/Graphics to save space.
}

// -------------------------------------------------------------------------
// 💊 3. THE STRING ARCHITECTURE
// -------------------------------------------------------------------------
fn string_examples() {
    // [THE WAREHOUSE] - Stored in the Heap
    let s1 = String::from("Zion");   // Constructor
    let s2 = "Forge".to_string();    // Conversion from literal
    
    // [THE WINDOW] - Stored on the Stack
    let view: &str = &s1;            // A reference to the warehouse
    let literal: &str = "Matrix";    // Fixed truth baked into the binary
}

// -------------------------------------------------------------------------
// 💊 4. TYPE CASTING (The Identity Shift)
// -------------------------------------------------------------------------
fn casting_example() {
    let small: u8 = 10;
    let big = small as i32;          // Promoted to a larger container
}

// =========================================================================
// 💡 PORTFOLIO "MOFO" TIP (ARCHITECT'S LAW):
// =========================================================================
// "I utilize Explicit Primitive Selection to ensure memory efficiency. 
// I distinguish between fixed-width integers for storage and pointer-sized 
// integers (usize) for memory indexing. By leveraging Heap-allocated Strings 
// only when mutation is required and defaulting to Stack-based slices (&str) 
// for read-only access, I optimize the system's memory footprint and 
// minimize latency."
// =========================================================================

fn main() {
    println!("--- Manifest Loaded Into Neural Net ---");
}


fn casting_example() {
    // 1. You drop a 1-byte plate on the stack.
    let small: u8 = 10; 

    // 2. The Architect looks at 'small', sees the value '10', 
    //    and creates a BRAND NEW 4-byte plate called 'big'.
    let big = small as i32; 

    // 🔬 THE REALITY CHECK:
    println!("Small (1 byte) is still here: {}", small);
    println!("Big (4 bytes) is also here:  {}", big);
} // 3. The simulation ends. BOTH are deleted here.