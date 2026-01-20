## 2025-05-18 - [FastAPI Blocking Event Loop]
**Learning:** `async def` path operations in FastAPI run on the main event loop. Calling synchronous blocking functions (like model inference) directly inside them halts the entire server, preventing health checks and concurrent requests.
**Action:** Always wrap synchronous CPU-bound tasks in `fastapi.concurrency.run_in_threadpool` (and await it) or use `def` (sync) path operations to let FastAPI handle threading automatically.
