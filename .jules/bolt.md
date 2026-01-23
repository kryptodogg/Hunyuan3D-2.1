## 2026-01-23 - [Blocking Async Routes]
**Learning:** FastAPI `async def` routes execute on the main event loop. Placing CPU-bound blocking calls (like model inference) directly in these routes freezes the entire server, preventing health checks or concurrent requests.
**Action:** Always wrap synchronous blocking calls in `async def` routes with `await fastapi.concurrency.run_in_threadpool(...)` or `asyncio.to_thread(...)`.

## 2026-01-23 - [Module-Level Side Effects]
**Learning:** `api_server.py` initializes a logger at the module level which attempts to create a file in `gradio_cache`. If this directory doesn't exist (it's created in `if __name__ == "__main__"`), imports fail.
**Action:** When testing modules with side effects at import time, ensure the environment (directories, env vars) is set up before import, or mock the side-effect-causing functions.
