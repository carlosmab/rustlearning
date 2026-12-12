# M4.R2 State machine as an enum

Module 4: Types as memory guarantees. Context and Python contrast: `../README.md`.

Task: model a connection with `enum State { Closed, Listening { port: u16 }, Connected { peer: String, bytes_sent: u64 }, Closing }` and `enum Event { Listen(u16), Accept(String), Send(u64), Close }`. Implement `fn on_event(self, ev: Event) -> Result<State, String>`. Apply the events in order and print each transition; stop at the first error. Then add a `TimeWait` state and record the error.

Input: `Listen(8080)`, `Accept("10.0.0.2")`, `Send(512)`, `Send(256)`, `Close`, `Send(1)`

Expected output:

```
Closed -> Listening { port: 8080 }
Listening { port: 8080 } -> Connected { peer: "10.0.0.2", bytes_sent: 0 }
Connected { peer: "10.0.0.2", bytes_sent: 0 } -> Connected { peer: "10.0.0.2", bytes_sent: 512 }
Connected { peer: "10.0.0.2", bytes_sent: 512 } -> Connected { peer: "10.0.0.2", bytes_sent: 768 }
Connected { peer: "10.0.0.2", bytes_sent: 768 } -> Closing
error: invalid event Send(1) in state Closing
```

Expected compiler error, after adding `TimeWait`: `E0004` (non-exhaustive patterns: `State::TimeWait` not covered).

Rules: no wildcard `_` arms; derive `Debug` for both enums.

Explain: why `on_event` takes `self` by value; how the compiler tracks every place a new state must be handled; what Python's `match` does with an unhandled case.
