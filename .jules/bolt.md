## 2026-01-25 - Async Def Blocking in FastAPI
**Learning:** `async def` endpoints in FastAPI run on the main event loop. Calling synchronous CPU-bound functions (like model inference) directly within them blocks the entire loop, freezing other endpoints (e.g., `/health`).
**Action:** Always wrap synchronous blocking calls in `await run_in_threadpool(...)` when inside an `async def` handler to maintain responsiveness.
