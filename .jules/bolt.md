## 2026-01-30 - FastAPI Blocking Async Routes
**Learning:** `async def` endpoints in FastAPI run on the main event loop. Calling synchronous blocking code (like `worker.generate`) directly inside them blocks the entire server, making it unresponsive to health checks and other requests.
**Action:** Always wrap synchronous blocking calls in `async def` routes with `await run_in_threadpool(...)` or `asyncio.to_thread(...)`. Verify non-blocking behavior by hitting a lightweight endpoint (like `/health`) while a heavy request is processing.
