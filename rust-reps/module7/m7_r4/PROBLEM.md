# M7.R4 Deadlock and poisoning

Module 7: Real parallelism, Send/Sync and atomics. Context and Python contrast: `../README.md`.

Task: write two threads that each lock mutexes `A` and `B` in opposite order with a short sleep between the locks, and observe the hang. Fix it by locking in a consistent order. Then create `Mutex::new(0u32)`, spawn a thread that locks it, sets it to 1, and panics, and recover the value in `main`.

Input: the scenarios above.

Expected output, fixed version (line order may vary):

```
thread 1 done
thread 2 done
```

Expected output, poisoning:

```
lock poisoned: true
recovered value: 1
```

Explain: why the compiler accepts the deadlocking version; what Rust guarantees about concurrency and what it does not; what poisoning signals to the next thread.
