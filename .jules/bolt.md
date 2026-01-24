## 2026-01-24 - Async Def Blocking in FastAPI
**Learning:** `async def` endpoints in FastAPI run on the main event loop. Calling synchronous blocking code (like model inference) directly inside them freezes the entire server, blocking health checks and other requests.
**Action:** Always wrap heavy synchronous operations in `fastapi.concurrency.run_in_threadpool` or `asyncio.to_thread` when using `async def`.
