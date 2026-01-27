## 2026-01-27 - FastAPI Async Blocking
**Learning:** `async def` endpoints in FastAPI run on the main event loop. Calling synchronous blocking functions (like model inference) directly within them blocks the entire server, causing unrelated requests (like health checks) to hang.
**Action:** Always wrap blocking operations in `async def` endpoints with `fastapi.concurrency.run_in_threadpool` or `asyncio.to_thread`.
