# Module 8: Async internals

An `async fn` compiles to a state machine that implements `Future`. Nothing runs until an executor calls `poll`; the future returns `Pending` or `Ready`, and registers a `Waker` to be polled again. Rust ships no runtime: Tokio, smol, and others are libraries. Because the state machine can hold references to its own fields across `.await`, it must not move once polled, which is what `Pin` guarantees.

**Python contrast**: `asyncio` coroutines are generator-based objects driven by one built-in event loop on one thread. Rust futures are plain structs sized at compile time, can run on a multi-threaded executor, and must be `Send` to cross threads. Calling an `async fn` in either language produces an inert object until it is awaited or scheduled.

**Recall drill**

1. What does an `async fn` compile to?
2. What does `poll` return, and who calls it again?
3. Why does `Pin` exist?
4. Why can a future be `!Send`, and when does that matter?
5. What happens when a CPU-heavy function runs inside an async task, in Rust and in asyncio?
