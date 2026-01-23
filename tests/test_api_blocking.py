import sys
import os
sys.path.append(os.getcwd())
from unittest.mock import MagicMock

# Mock heavy dependencies
sys.modules['torch'] = MagicMock()
sys.modules['torch.cuda'] = MagicMock()
sys.modules['hy3dshape'] = MagicMock()
sys.modules['hy3dpaint'] = MagicMock()
sys.modules['hy3dshape.rembg'] = MagicMock()
sys.modules['hy3dshape.utils'] = MagicMock()
sys.modules['textureGenPipeline'] = MagicMock()
sys.modules['hy3dpaint.convert_utils'] = MagicMock()
sys.modules['PIL'] = MagicMock()
sys.modules['PIL.Image'] = MagicMock()
sys.modules['trimesh'] = MagicMock()

# Mock model_worker module to avoid importing it and its dependencies
mock_model_worker_module = MagicMock()
mock_worker_class = MagicMock()
mock_model_worker_module.ModelWorker = mock_worker_class
sys.modules['model_worker'] = mock_model_worker_module

import threading
import time
import requests
import uvicorn
import pytest
from fastapi.testclient import TestClient

# Import app after mocking
# We need to make sure api_server uses our mock worker
import api_server

# Define a blocking generate function
def blocking_generate(uid, params):
    time.sleep(2)
    return "path/to/file", uid

# Patch the worker in api_server
mock_worker_instance = MagicMock()
mock_worker_instance.generate = blocking_generate
api_server.worker = mock_worker_instance

def run_server():
    uvicorn.run(api_server.app, host="127.0.0.1", port=8084, log_level="error")

def test_blocking_behavior():
    # Start server in thread
    server_thread = threading.Thread(target=run_server, daemon=True)
    server_thread.start()

    # Wait for server to start
    time.sleep(2)

    # Send blocking request in a separate thread
    def call_generate():
        try:
            requests.post("http://127.0.0.1:8084/generate", json={"image": "test", "remove_background": False})
        except:
            pass

    t = threading.Thread(target=call_generate)
    t.start()

    # Ensure generate has reached the server and started blocking
    time.sleep(0.5)

    # Send health request
    start = time.time()
    try:
        resp = requests.get("http://127.0.0.1:8084/health", timeout=5)
        assert resp.status_code == 200
    except Exception as e:
        pytest.fail(f"Health check failed: {e}")

    duration = time.time() - start
    print(f"Health check took {duration:.4f} seconds")

    # With the bug, this should be > 1.0s (blocked by generate)
    # With the fix, this should be < 0.2s

    # For now, we expect it to fail (be blocked) so we can confirm the reproduction
    # Later we will update this assertion or use it to verify the fix

    # If we are verifying the fix, we expect duration < 1.0
    # If we are reproducing the bug, we expect duration > 1.0

    # Since this is the test suite that will run AFTER the fix, we expect it to be fast.
    if duration > 1.0:
        pytest.fail("Health check was blocked by generate request")
    else:
        print("SUCCESS: Health check was not blocked")

if __name__ == "__main__":
    test_blocking_behavior()
