## 2026-02-04 - Blocking operations in async FastAPI endpoints
**Learning:** `async def` endpoints in FastAPI run on the main event loop. Calling synchronous heavy functions (like model inference) directly blocks the loop, causing the entire server to hang.
**Action:** Wrap synchronous blocking calls in `await run_in_threadpool(...)` to offload them to a thread pool.
