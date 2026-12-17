"""Exercise the compiled API over HTTP, optionally requiring database readiness."""
from pathlib import Path
import argparse
import json
import os
import socket
import subprocess
import time
import urllib.error
import urllib.request

parser = argparse.ArgumentParser()
parser.add_argument("--database", action="store_true")
args = parser.parse_args()
root = Path(__file__).resolve().parents[1]
with socket.socket() as probe:
    probe.bind(("127.0.0.1", 0))
    port = probe.getsockname()[1]
environment = dict(os.environ)
environment["PETFINDER_BIND"] = f"127.0.0.1:{port}"
if not args.database:
    environment.pop("DATABASE_URL", None)
elif not environment.get("DATABASE_URL"):
    parser.error("--database requires DATABASE_URL")
process = subprocess.Popen([str(root / "target/debug/petfinder-api")], cwd=root, env=environment)
base = f"http://127.0.0.1:{port}"
try:
    for attempt in range(100):
        if process.poll() is not None:
            raise RuntimeError("API exited before becoming live")
        try:
            with urllib.request.urlopen(base + "/healthz", timeout=1) as response:
                assert json.load(response)["status"] == "ok"
            break
        except (OSError, urllib.error.URLError):
            time.sleep(0.1)
    else:
        raise RuntimeError("API did not become live within 10 seconds")
    with urllib.request.urlopen(base + "/api/v1/foundation") as response:
        status = json.load(response)
    assert status["model_loaded"] is False
    assert status["payments"] == "simulation"
    assert status["database_configured"] == args.database
    if args.database:
        with urllib.request.urlopen(base + "/readyz") as response:
            assert json.load(response)["status"] == "ready"
    else:
        try:
            urllib.request.urlopen(base + "/readyz")
            raise AssertionError("Missing database must not report readiness")
        except urllib.error.HTTPError as error:
            assert error.code == 503
    with urllib.request.urlopen(base + "/metrics") as response:
        assert "petfinder_health_checks_total" in response.read().decode()
    print("API HTTP smoke check passed.")
finally:
    process.terminate()
    try:
        process.wait(timeout=5)
    except subprocess.TimeoutExpired:
        process.kill()
        process.wait()
