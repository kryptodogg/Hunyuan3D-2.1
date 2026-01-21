## 2025-02-23 - [Blocking Event Loop in FastAPI]
**Learning:** Found that `async def` endpoints in FastAPI run on the main event loop. A synchronous long-running call (like model inference) inside `async def` blocks the entire server, including health checks.
**Action:** Wrap blocking synchronous calls in `fastapi.concurrency.run_in_threadpool` to offload them to a thread, keeping the event loop responsive. Ensure thread safety (e.g., using Semaphores/Locks) if the underlying resource (like a GPU model) is not thread-safe.
