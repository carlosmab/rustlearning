# Capstone: concurrent key-value server
The capstone is a networked in-memory key-value store with a Redis-like text protocol (`GET`, `SET`, `DEL`, `EXPIRE`). It combines every module in one program of roughly 1,500 lines.

| Part | Requirement | Modules |
| --- | --- | --- |
| Protocol parser | Zero-copy parsing of commands from a byte buffer, with partial-frame handling | 3, 4 |
| Errors | One error enum, no `unwrap` outside `main`, protocol errors returned to the client | 4 |
| Storage | Sharded map: N shards of `Mutex<HashMap>`, shard chosen by hash | 7 |
| Eviction | LRU with a capacity limit, built on an index-based arena or an unsafe intrusive list | 5, 6 |
| Server v1 | One OS thread per connection, with a thread pool you write | 7 |
| Server v2 | Tokio tasks, with expiry driven by a timer task | 8 |
| Connection API | Typestate client handle: `Disconnected`, `Connected`, `Authenticated` | 9 |
| Verification | Miri on the unsafe parts, `loom` on the shard logic, benchmarks of v1 vs v2 | 6, 7 |
| Python twin | The same server in Python `asyncio`, benchmarked against v2 | all |

Input, a client session over TCP:

```
SET name rust
GET name
GET missing
EXPIRE name 1
(wait 1.1 s)
GET name
FOO
```

Expected output, the server's replies:

```
OK
"rust"
(nil)
OK
(nil)
ERR unknown command 'FOO'
```

Done when: both server versions pass an integration test suite, the benchmark table compares v1, v2, and the Python twin at 1, 10, and 100 concurrent clients, and a written design note explains each ownership and synchronization choice. The capstone closes with a 45-minute mock interview in this thread covering all recall drills.
