# Module 1: Memory model, values, moves and drop

Every Rust value has a fixed size known at compile time, a location (stack, heap, or static memory), and exactly one owner. When the owner goes out of scope, the value is dropped deterministically. Assignment of a non-`Copy` value moves it: the bytes are copied and the source becomes unusable.

**Python contrast**: every CPython value is a heap-allocated object with a reference count and a type pointer (`sys.getsizeof(0)` is 28 bytes). A variable is a name bound to a reference, and assignment copies the reference, never the object. Rust stores values inline at their declared size, on the stack by default, and assignment transfers the value itself.

**Rustlings consolidation**: `variables`, `primitive_types`, `vecs`, `move_semantics`.

**Recall drill**

1. What exactly happens in memory when a `String` is moved?
2. Difference between `Copy` and `Clone`, and why `String` cannot be `Copy`.
3. Draw the memory layout of a `String` and a `&str`.
4. In what order are locals, fields, and vector elements dropped?
5. Why is `mem::forget` a safe function?
6. What does `b = a` do in Python, and what does it do in Rust?
