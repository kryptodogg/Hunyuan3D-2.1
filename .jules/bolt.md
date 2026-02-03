## 2025-02-19 - [Blocking Async Endpoints]
**Learning:** `async def` endpoints in FastAPI run on the main event loop. Calling synchronous heavy functions (like model generation) directly inside them blocks the entire server, causing health checks and other requests to time out.
**Action:** Always wrap synchronous blocking calls in `async def` endpoints with `await run_in_threadpool(...)` to offload them to a separate thread.
