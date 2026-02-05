## 2026-02-05 - Async Def Blocking Event Loop
**Learning:** In FastAPI, `async def` endpoints run on the main event loop. Calling synchronous blocking code (like PyTorch inference) directly within them blocks the entire server, making it unresponsive to other requests (like health checks).
**Action:** Always wrap synchronous blocking calls in `await run_in_threadpool(...)` or `asyncio.to_thread(...)` when used inside `async def` endpoints to ensure the event loop remains unblocked.
