# rust-reps

Workspace for the Rust systems learning program. Each rep is one crate: read `PROBLEM.md`, write code in `src/main.rs`, answer in `NOTES.md`.

## How the program works

The program is 10 modules and a capstone, 47 reps in total. Each rep isolates one mechanism of the machine or the compiler, and asks for code plus a short written explanation. The code proves the behavior; the explanation proves the model.

**Rep format**

- **Task**: a short, concrete program to write.
- **Input**: the exact data the program receives.
- **Expected output**: the exact text the program prints, or the exact compiler error code. Where a value depends on the machine (addresses, timings), the output shows `<placeholder>` and states the property that must hold. All sizes assume a 64-bit x86\_64 or aarch64 target.
- **Rules**: constraints that force the mechanism into view (no `clone()`, no `unsafe`, no crates).
- **Explain**: 2 or 3 questions answered in `NOTES.md`, 3 to 8 sentences each.

**Review loop**

1. Work in one Cargo workspace, `rust-reps/`, one crate per rep named by its ID (`m2_r3`).
2. Paste the code and `NOTES.md` in this thread, or push to a GitHub repo and share the link.
3. Review covers correctness, the mental model in the notes, idiom, and soundness (rubric at the end).
4. A rep is closed when the review finds no model errors. Code style alone does not block a rep.

**Compiler errors are part of the work.** When the compiler rejects code, paste the full error in `NOTES.md` with a line on which rule it enforced and what bug it prevented. Those notes are the core of the program.

**Retention system for interviews**

Each module ends with a recall drill: interview-style questions answered from memory, then checked in this thread. Knowledge holds through retrieval, spacing, and explanation, so every module runs on this cycle:

1. **Reps**: the module's problems, with notes.
2. **Rustlings consolidation**: the listed Rustlings exercises, done fast, as a check on syntax and standard library fluency.
3. **Recall drill, day 0**: answer every question from memory in writing, no notes, then post the answers for review.
4. **Spoken answer**: pick two questions and answer each out loud in under 2 minutes, as in an interview.
5. **Spaced re-drills**: ask "drill me on M3" at +1 day, +1 week, and +1 month. Each re-drill uses new variants of the questions, not the originals.
6. **Mixed drill**: after modules 3, 6, and 9, one drill mixes questions from all earlier modules.

Every module also carries a **Python contrast**: the same mechanism as CPython implements it. The contrast questions in each drill train both languages at once and give an anchor for recall.

**Toolchain**

| Tool | Purpose |
| --- | --- |
| `rustup`, stable + nightly | Compiler; nightly for Miri and sanitizers |
| `cargo clippy` | Lints that teach idioms |
| Miri (`cargo +nightly miri run`) | Detects undefined behavior in unsafe code |
| AddressSanitizer (`RUSTFLAGS=-Zsanitizer=address`) | Detects memory errors at runtime |
| [Compiler Explorer](https://godbolt.org) | Assembly and MIR for small snippets |
| `cargo-show-asm`, `cargo-expand` | Assembly and macro expansion locally |
| `loom` | Exhaustive testing of concurrent code |
| `criterion` or `divan` | Benchmarks |

**Reading companions**: [The Rust Book](https://doc.rust-lang.org/book/), [The Rustonomicon](https://doc.rust-lang.org/nomicon/), [Rust Atomics and Locks](https://marabos.nl/atomics/), [Asynchronous Programming in Rust](https://rust-lang.github.io/async-book/), [Rust Reference](https://doc.rust-lang.org/reference/).

## Review rubric

| Dimension | What the review checks | Blocks closing |
| --- | --- | --- |
| Mental model | Notes explain the mechanism correctly, in memory and compiler terms | Yes |
| Correctness | Code meets "Done when" and passes tests | Yes |
| Soundness | Every `unsafe` block has a valid SAFETY argument; Miri is clean | Yes |
| Constraints | Rep constraints are respected | Yes |
| Compiler dialogue | Each rejected attempt is recorded with the rule it enforced | Yes |
| Idiom | Clippy-clean; standard library types used where they fit | No |
| Performance | Measurements, where asked, are taken in release mode and explained | No |

A review returns one of three verdicts: **Closed**, **Fix** (a listed issue in a blocking dimension), or **Rethink** (the mental model in the notes is wrong; the rep repeats after a short explanation).
