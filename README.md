
# Wrapper/Deref Pattern Demo

An interactive demonstration of Rust's `Deref` trait and the wrapper pattern, with stack trace visualization to prove when `Deref::deref()` is invoked.

## What This Demonstrates

This project shows how the `Deref` trait enables transparent access to wrapped types in Rust.

### Understanding the `&*` Pattern

The `&*` pattern confused me at first! Here's what's happening:

We have `OwnedBlock`, a wrapper around `Block` (which is private). When functions expect `&Block` instead of `&OwnedBlock`, we use the `&*owned_block` pattern to:
1. **Dereference** (`*`) - Calls the `Deref` trait to get the inner `Block`
2. **Borrow** (`&`) - Takes a reference to that inner `Block`

**`&*owned_block` is syntactic sugar for calling the `Deref` trait**, specifically `owned_block.deref()`, which in this case is functionally equivalent to calling `owned_block.inner()` - both return `&Block`.

The demo illustrates three different ways to access inner data from a wrapper type:

1. **`&*` pattern** - Syntactic sugar that invokes `Deref::deref()`
2. **`.inner()` method** - Explicit method call that bypasses `Deref`
3. **Method calls** - Automatic deref coercion (e.g., `owned_block.display()`)

## Running the Demo

```bash
# Interactive demo with backtrace enabled
cargo demo

# Standard run
cargo run
```

## Example Output

```console
╔════════════════════════════════════════════════════╗
║         Wrapper/Deref Pattern Demo                ║
╚════════════════════════════════════════════════════╝

Choose a method to invoke:
  1) process_block(&*owned_block)     - Uses Deref via &*
  2) process_block(owned_block.inner()) - Direct method call
  3) owned_block.display()             - Method via Deref coercion
  4) Compare memory addresses
  q) Quit

Your choice: 1

▶ Executing: process_block(&*owned_block)

  ✓ Called Deref::deref()!
  Stack trace (relevant frames):
  3: <wrapper_deref_demo::OwnedBlock as core::ops::deref::Deref>::deref
  4: wrapper_deref_demo::main
  → Inside process_block():
      Block { name: 'my_block', value: 42 }

╔════════════════════════════════════════════════════╗
║         Wrapper/Deref Pattern Demo                ║
╚════════════════════════════════════════════════════╝

Choose a method to invoke:
  1) process_block(&*owned_block)     - Uses Deref via &*
  2) process_block(owned_block.inner()) - Direct method call
  3) owned_block.display()             - Method via Deref coercion
  4) Compare memory addresses
  q) Quit

Your choice: 2

▶ Executing: process_block(owned_block.inner())

  ✓ Called .inner() method (no Deref involved)
  → Inside process_block():
      Block { name: 'my_block', value: 42 }

╔════════════════════════════════════════════════════╗
║         Wrapper/Deref Pattern Demo                ║
╚════════════════════════════════════════════════════╝

Choose a method to invoke:
  1) process_block(&*owned_block)     - Uses Deref via &*
  2) process_block(owned_block.inner()) - Direct method call
  3) owned_block.display()             - Method via Deref coercion
  4) Compare memory addresses
  q) Quit

Your choice: 3

▶ Executing: owned_block.display()

  ✓ Called Deref::deref()!
  Stack trace (relevant frames):
  3: <wrapper_deref_demo::OwnedBlock as core::ops::deref::Deref>::deref
  4: wrapper_deref_demo::main
  Block { name: 'my_block', value: 42 }

╔════════════════════════════════════════════════════╗
║         Wrapper/Deref Pattern Demo                ║
╚════════════════════════════════════════════════════╝

Choose a method to invoke:
  1) process_block(&*owned_block)     - Uses Deref via &*
  2) process_block(owned_block.inner()) - Direct method call
  3) owned_block.display()             - Method via Deref coercion
  4) Compare memory addresses
  q) Quit

Your choice: 4

▶ Comparing memory addresses:

  ✓ Called Deref::deref()!
  Stack trace (relevant frames):
  3: <wrapper_deref_demo::OwnedBlock as core::ops::deref::Deref>::deref
  4: wrapper_deref_demo::main

  ✓ Called .inner() method (no Deref involved)
  ref_via_deref points to: 0x16fcedd50
  ref_via_inner points to: 0x16fcedd50
  Same location? true
```

## Project Overview

The project consists of two main types:

- **`Block`**: The inner type containing actual data (name and value)
- **`OwnedBlock`**: A wrapper type that owns a `Block` and adds metadata

The `Deref` implementation on `OwnedBlock` allows:
- Using `&*owned_block` to coerce `&OwnedBlock` into `&Block`
- Transparent method calls to `Block` methods through deref coercion
- Compile-time safety while maintaining ergonomic access patterns

## Stack Trace Filtering

The `deref()` implementation captures and displays filtered stack traces showing only relevant frames:
- Frames containing `wrapper_deref_demo::` (your code)
- Frames containing `core::ops::deref::Deref` (the trait invocation)

This provides clear proof of when and how the `Deref` trait is invoked.

## Key Observations

- **Option 1** (`&*owned_block`): Shows `<wrapper_deref_demo::OwnedBlock as core::ops::deref::Deref>::deref` in the stack trace
- **Option 2** (`.inner()`): Shows `.inner() method (no Deref involved)` - direct access
- **Option 3** (`.display()`): Demonstrates automatic deref coercion for method calls
- **Option 4**: Proves both `&*` and `.inner()` reference the same memory location

## TIL summary

- The `&*` pattern is syntactic sugar for calling `Deref::deref()` - it dereferences then borrows
- `&*owned_block` and `owned_block.inner()` are functionally equivalent - both return `&Block`
- Method calls can automatically trigger deref coercion (no explicit `&*` needed)
- Both approaches reference the same memory location (proven in Option 4)
- The `.inner()` pattern provides an explicit alternative to `&*` for clarity

## References

- [The Rust Book - Deref Trait](https://doc.rust-lang.org/book/ch15-02-deref.html)
- [Rust Reference - Type Coercions](https://doc.rust-lang.org/reference/type-coercions.html#coercion-types)

## Build Commands

```bash
cargo build      # Build the project
cargo run        # Run without backtrace
cargo demo       # Run with RUST_BACKTRACE=1 (recommended)
cargo check      # Check code without building
```

## License

MIT License - see [LICENSE](LICENSE) file for details.
