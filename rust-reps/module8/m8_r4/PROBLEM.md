# M8.R4 `Send` across `.await`

Module 8: Async internals. Context and Python contrast: `../README.md`.

Task: in a Tokio multi-threaded runtime, spawn 1,000 tasks that each lock a shared `std::sync::Mutex<u64>`, call `tokio::time::sleep(1 ms).await` while holding the guard, and then increment. Record the error. Fix it two ways: release the guard before the `.await`, and switch to `tokio::sync::Mutex`.

Input: 1,000 tasks.

Expected compiler error, first version: `E0277` (future cannot be sent between threads safely; `MutexGuard` is not `Send`).

Expected output, both fixes:

```
counter: 1000
```

Explain: why holding the guard makes the whole future `!Send`; when an async mutex is the right tool; what happens to other tasks when a task runs CPU-heavy code without awaiting, in Tokio and in asyncio.
