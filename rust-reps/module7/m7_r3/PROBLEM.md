# M7.R3 Channels and a pipeline

Module 7: Real parallelism, Send/Sync and atomics. Context and Python contrast: `../README.md`.

Task: build a 3-stage pipeline with one thread per stage, connected by `mpsc::sync_channel(1024)`: stage 1 reads lines from a file, stage 2 parses the number after the comma, stage 3 counts lines and sums numbers. Generate the input file first.

Input: a file with 1,000,000 lines of the form `item-<i>,<i % 100>` for `i` in `0..1_000_000`.

Expected output:

```
lines: 1000000
sum: 49500000
pipeline shut down cleanly
```

Rules: no explicit shutdown message; each stage ends when its input channel closes.

Explain: how ownership of each `String` moves through the channels; why dropping the sender ends the next stage's loop; what the bound of 1024 does when stage 3 is slow.
