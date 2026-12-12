# M7.R5 Spinlock and memory ordering

Module 7: Real parallelism, Send/Sync and atomics. Context and Python contrast: `../README.md`.

Task: implement `SpinLock<T>` with `AtomicBool` and `UnsafeCell<T>`, returning a guard that unlocks on drop. Add `unsafe impl<T: Send> Sync for SpinLock<T>` with a SAFETY comment. Increment a counter through the lock from 8 threads. Then write a `loom` test, weaken both orderings to `Relaxed`, and run `loom` again.

Input: 8 threads × 100,000 increments.

Expected output:

```
spinlock total: 800000
```

Expected `loom` results: passes with `Acquire` on lock and `Release` on unlock; fails with `Relaxed`.

Explain: what `Acquire` and `Release` establish between the unlocking thread and the next locking thread; why the `Relaxed` version can pass on x86 and still be wrong; why the bound is `T: Send` and not `T: Sync`.
