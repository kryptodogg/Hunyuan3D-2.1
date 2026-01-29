## 2026-01-29 - [FastAPI Blocking Event Loop]
**Learning:** `async def` endpoints in FastAPI run on the main event loop. Calling synchronous CPU-bound code (like ML inference) directly inside them blocks the entire server.
**Action:** Wrap synchronous blocking calls in `await fastapi.concurrency.run_in_threadpool(func, *args)` to offload them to a separate thread.
