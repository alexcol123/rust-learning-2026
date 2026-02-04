# Rust Learning Notes

Personal reference files for learning Rust.

## Project Structure

```
rust-notes/
├── Cargo.toml
├── README.md
└── src/bin/
    └── 01-heaps-and-stacks.rs
```

When you add new lessons, just drop them in `src/bin/` (e.g., `02-ownership.rs`) and run with `cargo run --bin 02-ownership`.

## Files

| # | Topic | Description |
|---|-------|-------------|
| 01 | [Heaps and Stacks](src/bin/01-heaps-and-stacks.rs) | Stack vs heap memory, constants, Vec, String, slices |

## How to Run

```bash
cargo run --bin 01-heaps-and-stacks
```

## Topics to Add

- [ ] Ownership
- [ ] Borrowing & References
- [ ] Lifetimes
- [ ] Structs & Enums
- [ ] Pattern Matching
- [ ] Error Handling (Result, Option)
- [ ] Traits
- [ ] Generics
- [ ] Closures
- [ ] Iterators
- [ ] Smart Pointers (Box, Rc, RefCell)
- [ ] Concurrency (threads, async)
