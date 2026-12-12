# M8.R1 Hand-written future

Module 8: Async internals. Context and Python contrast: `../README.md`.

Task: implement `struct Delay { deadline: Instant, ... }` with `impl Future for Delay` by hand. On the first `Pending`, spawn a thread that sleeps until the deadline and calls the stored `Waker`. Run three delays concurrently with `tokio::join!` and print each completion.

Input: delays of 300 ms, 200 ms, and 100 ms, started in that order.

Expected output:

```
done 100ms
done 200ms
done 300ms
total: <ms> ms
```

The property that must hold: the total is close to 300 ms, not 600 ms.

Explain: the contract between `poll`, `Pending`, and `Waker`; what happens if `poll` returns `Pending` without arranging a wake; how `asyncio.sleep` arranges its own wake-up.
