# Module 6: Unsafe Rust and classic memory bugs

`unsafe` unlocks five operations: dereferencing raw pointers, calling unsafe functions, accessing mutable statics, implementing unsafe traits, and accessing union fields. It does not turn off the borrow checker. Inside `unsafe`, the programmer upholds the invariants the compiler normally proves, and any violation is undefined behavior (UB). A safe API built on unsafe code is sound only if no safe caller can trigger UB through it.

**Python contrast**: Python code is memory-safe because the interpreter is the unsafe layer. CPython and its C extensions carry every bug class in this module, and `ctypes` lets Python code segfault. In Rust, the unsafe layer is marked with a keyword inside the same language and checked by tools like Miri.

**Recall drill**

1. Name the five operations `unsafe` enables.
2. What is undefined behavior, and why can it break code far from the bug?
3. What makes a safe API over unsafe code sound?
4. What do Miri and AddressSanitizer each detect?
5. Why does `MyVec<T>` need `PhantomData<T>`?
6. Where does unsafe code live in a Python program?
