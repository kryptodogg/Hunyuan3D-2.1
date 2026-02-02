## 2026-02-02 - Async Blocking in FastAPI
**Learning:** FastAPI's `async def` endpoints run on the main event loop. Calling synchronous CPU-bound code (like model inference) directly inside them blocks the entire server, preventing other requests (like health checks) from being processed.
**Action:** Wrap synchronous heavy operations in `await run_in_threadpool(func, *args)` to offload them to a separate thread, keeping the event loop responsive.
