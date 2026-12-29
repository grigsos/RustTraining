<!-- Parked from old ch04 (lines 324-343), for the future ch07 Structs and Methods.
Findings still to apply (findings/ch04.md 5 and 6): `{ ... }` is not Rust, so add `struct MyStruct;` and use
`{ todo!() }`; put one comment above the three Python defs ("all three look identical in Python"). -->

### Methods: self vs &self vs &mut self
```rust
// In Python, `self` is always a mutable reference to the object.
// In Rust, you choose:

impl MyStruct {
    fn new() -> Self { ... }                // No self — "static method" / "classmethod"
    fn read_only(&self) { ... }             // &self — borrows immutably (can't modify)
    fn modify(&mut self) { ... }            // &mut self — borrows mutably (can modify)
    fn consume(self) { ... }                // self — takes ownership (object is moved)
}

// Python equivalent:
// class MyStruct:
//     @classmethod
//     def new(cls): ...                    # No instance needed
//     def read_only(self): ...             # All three are the same in Python:
//     def modify(self): ...                # Python self is always mutable
//     def consume(self): ...               # Python never "consumes" self
```
