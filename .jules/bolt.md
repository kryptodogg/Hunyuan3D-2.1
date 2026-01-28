## 2026-01-28 - Async Blocking in FastAPI
**Learning:** `async def` endpoints in FastAPI run on the main event loop. Calling synchronous blocking code (like `time.sleep` or heavy CPU/GPU work) directly inside them freezes the entire server, blocking other concurrent requests (like health checks).
**Action:** Use `fastapi.concurrency.run_in_threadpool` or `asyncio.to_thread` to offload blocking synchronous calls to a separate thread, ensuring the main loop remains responsive.
