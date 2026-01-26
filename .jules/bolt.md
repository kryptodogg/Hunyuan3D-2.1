## 2024-05-23 - [Blocking FastAPI Async Routes]
**Learning:** Defining an endpoint with `async def` in FastAPI runs it on the main event loop. Performing blocking operations (like heavy ML inference) directly in such endpoints freezes the entire server, preventing other requests (like health checks) from being processed.
**Action:** Always wrap synchronous blocking calls in `fastapi.concurrency.run_in_threadpool` or `asyncio.to_thread` when inside an `async def` handler. Ensure concurrency semaphores are respected by acquiring them *before* offloading to the thread.
