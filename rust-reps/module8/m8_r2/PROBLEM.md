# M8.R2 Minimal executor

Module 8: Async internals. Context and Python contrast: `../README.md`.

Task: write a single-threaded executor: a queue of tasks, each holding a `Mutex<Option<Pin<Box<dyn Future<Output = ()> + Send>>>>`, and a waker built by implementing `std::task::Wake` for `Arc<Task>` that pushes the task back on the queue. Spawn 1,000 tasks that each await a 10 ms `Delay` from M8.R1 and then increment an `AtomicUsize`.

Input: 1,000 tasks × 10 ms delay.

Expected output:

```
completed 1000 tasks in <ms> ms
```

The property that must hold: the time is far below 10 seconds.

Rules: no async crates.

Explain: what your executor's main loop shares with the asyncio event loop; what the waker does when called; when the executor knows it can exit.
