# M7.R2 Making a data race fail to compile

Module 7: Real parallelism, Send/Sync and atomics. Context and Python contrast: `../README.md`.

Task: increment a shared counter 100,000 times from each of 8 threads. Write four versions: a plain `u64` captured by `&mut` in `thread::scope`, `Rc<RefCell<u64>>` with `thread::spawn`, `Arc<Mutex<u64>>`, and `AtomicU64` with `fetch_add`. Then write the Python version with 8 threads, no lock, and the body `tmp = counter; time.sleep(0); counter = tmp + 1`.

Input: 8 threads × 100,000 increments.

Expected compiler errors: plain `u64`: `E0499` (cannot borrow `c` as mutable more than once at a time); `Rc<RefCell<u64>>`: `E0277` (`Rc<RefCell<u64>>` cannot be sent between threads safely).

Expected output, Rust:

```
mutex: 800000
atomic: 800000
```

Expected output, Python: a total far below 800000 that changes between runs.

Explain: which auto trait each error names and why `Rc` lacks it; why the Python version loses updates even with the GIL.
