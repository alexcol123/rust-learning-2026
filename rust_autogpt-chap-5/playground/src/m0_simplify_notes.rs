#![allow(dead_code)]
// ============================================================================
// M0: SIMPLIFIED NOTES - THE "WHY" BEHIND RUST CONCEPTS
// ============================================================================
// "Welcome to the desert of the real."
// This file explains Rust concepts with Matrix analogies.
// Understanding the "why" makes the "what" easier to remember.
// ============================================================================

// ============================================================================
// SELF, &SELF, &MUT SELF - METHOD SIGNATURES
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
//   Matrix analogy (The Red Pill)
//   ┌───────────┬─────────────────────────────────────────────────────────┐
//   │ Signature │                    Matrix analogy                       │
//   ├───────────┼─────────────────────────────────────────────────────────┤
//   │ &self     │ Neo SEES the pill — he can look, but not take it yet    │
//   ├───────────┼─────────────────────────────────────────────────────────┤
//   │ &mut self │ Morpheus UPGRADES Neo — modifies his mind, returns him  │
//   ├───────────┼─────────────────────────────────────────────────────────┤
//   │ self      │ Neo SWALLOWS the pill — it's gone, no going back        │
//   └───────────┴─────────────────────────────────────────────────────────┘
//
//   Matrix analogy (The Construct / Training Program)
//   ┌───────────┬─────────────────────────────────────────────────────────┐
//   │ Signature │                  Construct analogy                      │
//   ├───────────┼─────────────────────────────────────────────────────────┤
//   │ &self     │ Tank SHOWS Neo the program — Neo observes, can't change │
//   ├───────────┼─────────────────────────────────────────────────────────┤
//   │ &mut self │ Tank UPLOADS to Neo — Neo's mind is modified, returned  │
//   ├───────────┼─────────────────────────────────────────────────────────┤
//   │ self      │ Neo BECOMES the program — "I know Kung Fu" (consumed)   │
//   └───────────┴─────────────────────────────────────────────────────────┘
//
// WHY does Rust do this?
// -----------------------
// "The Matrix is a system, Neo. But Rust is your ally."
//
// Rust tracks ownership to prevent bugs at compile time:
//   - No dangling pointers (no "residual self-image" bugs)
//   - No data races (no two Agents modifying the same thing)
//   - No use-after-free bugs (no using Neo after he's unplugged)
//
// The compiler enforces: ONE owner, or MANY readers, or ONE writer.
// Like the Matrix: many can OBSERVE, but only the Architect can MODIFY.
// ============================================================================

struct RedPill {
    truth: String,
    potency: u32,
}

impl RedPill {
    // &self - Neo looks at the pill (read-only)
    fn show_to_neo(&self) {
        println!("Neo sees the {} pill", self.truth);
    }

    // &mut self - Morpheus upgrades the pill (modify and return)
    fn upgrade(&mut self) {
        self.potency += 100;
        println!("Pill upgraded! Potency now: {}", self.potency);
    }

    // self - Neo swallows the pill (consumed, gone forever)
    fn swallow(self) {
        println!("Neo swallows the pill... '{}' revealed!", self.truth);
        // pill is gone after this - "there is no spoon"
    }
}

// Usage example:
// let mut pill = RedPill { truth: "Reality".to_string(), potency: 50 };
// pill.show_to_neo();    // &self - just looking
// pill.upgrade();        // &mut self - modifying
// pill.swallow();        // self - consumed!
// pill.show_to_neo();    // ERROR: pill was moved (swallowed)!

// ============================================================================
// #[derive(...)] - AUTOMATIC TRAIT IMPLEMENTATION
// ============================================================================
//
//   ┌───────────┬─────────────────────────────────────────────────┐
//   │   Trait   │                   What it does                  │
//   ├───────────┼─────────────────────────────────────────────────┤
//   │ Debug     │ Allows {:?} printing for debugging              │
//   ├───────────┼─────────────────────────────────────────────────┤
//   │ Clone     │ Allows .clone() to make a deep copy             │
//   ├───────────┼─────────────────────────────────────────────────┤
//   │ PartialEq │ Allows == and != comparisons                    │
//   └───────────┴─────────────────────────────────────────────────┘
//
// WHY use derive?
// ---------------
// Without derive, you'd write ~30 lines of boilerplate code.
// Derive generates it automatically. It's idiomatic Rust.
//
//   ┌──────────────┬─────────────────────────────────────────────┐
//   │    Trait     │              When to derive                 │
//   ├──────────────┼─────────────────────────────────────────────┤
//   │ Debug        │ Almost always (essential for debugging)     │
//   ├──────────────┼─────────────────────────────────────────────┤
//   │ Clone        │ Yes, unless copying should be prevented     │
//   ├──────────────┼─────────────────────────────────────────────┤
//   │ PartialEq    │ Yes, if comparing instances makes sense     │
//   └──────────────┴─────────────────────────────────────────────┘
// ============================================================================

#[derive(Debug, Clone, PartialEq)]
struct Task {
    id: u32,
    title: String,
}

// Example usage:
// let t1 = Task { id: 1, title: "Learn".to_string() };
// println!("{:?}", t1);        // Debug
// let t2 = t1.clone();         // Clone
// assert!(t1 == t2);           // PartialEq

// ============================================================================
// Add more "WHY" notes here as you learn!
// ============================================================================
