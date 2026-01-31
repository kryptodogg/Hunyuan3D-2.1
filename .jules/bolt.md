## 2026-01-31 - Blocking Async Endpoints
**Learning:** FastAPI's `async def` endpoints run on the main event loop. Calling synchronous heavy functions (like model inference) directly inside them blocks the entire server, including health checks.
**Action:** Always wrap synchronous heavy calls in `await run_in_threadpool(...)` when inside an `async def` handler.
