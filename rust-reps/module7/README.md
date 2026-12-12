# Module 7: Real parallelism, Send/Sync and atomics

Rust threads are OS threads that run on separate cores at the same time. Two auto traits make data races a compile error: `Send` (ownership can move to another thread) and `Sync` (`&T` can be shared across threads). The compiler derives them from a type's fields. Deadlocks, livelocks, and logic races remain possible; data races in safe code do not.

**Python contrast**: CPython runs one thread of bytecode at a time under the GIL (optional only in the free-threaded build), so CPU-bound parallelism uses `multiprocessing` with pickled data copied between processes. Python threads still race on compound operations like `x += 1`, and nothing in the language flags it. Rust threads share memory directly, and the type system decides what may be shared.

**Rustlings consolidation**: `threads`.

**Recall drill**

1. What do `Send` and `Sync` mean, and which standard types are not each?
2. What does Rust guarantee about concurrency, and what does it not?
3. Why does `thread::spawn` require `'static` and `scope` does not?
4. What does `Acquire`/`Release` ordering establish?
5. How does the GIL affect CPU-bound and I/O-bound threads in Python?
