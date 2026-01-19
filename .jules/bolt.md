# Bolt's Journal

## 2025-02-18 - [FastAPI Blocking Async]
**Learning:** Mixing `async def` with synchronous blocking code (like heavy ML inference) in FastAPI blocks the entire event loop, making the server unresponsive to other requests (e.g., health checks).
**Action:** Always wrap blocking calls in `await run_in_threadpool(...)` or use `def` (instead of `async def`) for the route handler if it's purely synchronous.
