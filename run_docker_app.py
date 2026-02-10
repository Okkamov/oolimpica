#!/usr/bin/env python3
"""Build and run the Oolimpica web app container, then open the browser."""

from __future__ import annotations

import argparse
import shutil
import subprocess
import sys
import time
import urllib.request
import webbrowser
from pathlib import Path


IMAGE_NAME = "oolimpica-web"
CONTAINER_NAME = "oolimpica-web-app"
CONTAINER_PORT = 3000
DEFAULT_HOST_PORT = 3000
WAIT_TIMEOUT_SECONDS = 120


def run_command(
    command: list[str],
    cwd: Path | None = None,
    check: bool = True,
    capture: bool = False,
) -> subprocess.CompletedProcess[str]:
    """Run a shell command.

    Args:
        command: Command and arguments to execute.
        cwd: Working directory for the command.
        check: Raise on non-zero exit code.
        capture: When True, capture stdout/stderr instead of streaming
                 to the terminal.  Use for commands whose output is
                 inspected programmatically (e.g. ``docker ps``).
    """
    return subprocess.run(
        command,
        cwd=str(cwd) if cwd else None,
        capture_output=capture,
        text=True,
        check=check,
    )


def docker_available() -> bool:
    if shutil.which("docker") is None:
        return False
    try:
        run_command(["docker", "info"], check=True)
    except subprocess.CalledProcessError:
        return False
    return True


def ensure_clean_container(container_name: str) -> None:
    result = run_command(
        [
            "docker",
            "ps",
            "-a",
            "--filter",
            f"name=^{container_name}$",
            "--format",
            "{{.ID}}",
        ],
        check=True,
        capture=True,
    )
    if result.stdout.strip():
        run_command(["docker", "rm", "-f", container_name], check=True, capture=True)


def wait_for_http_ready(url: str, timeout_seconds: int) -> None:
    deadline = time.time() + timeout_seconds
    last_error: Exception | None = None
    while time.time() < deadline:
        try:
            with urllib.request.urlopen(url, timeout=3) as response:
                if 200 <= response.status < 500:
                    return
        except Exception as error:  # noqa: BLE001 - keep wait loop resilient
            last_error = error
            time.sleep(1)
    raise RuntimeError(f"Application did not become ready at {url}. Last error: {last_error}")


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(
        description="Build and run the Oolimpica frontend in Docker and open the browser."
    )
    parser.add_argument(
        "--port",
        type=int,
        default=DEFAULT_HOST_PORT,
        help=f"Host port to map to container port {CONTAINER_PORT}. Default: {DEFAULT_HOST_PORT}.",
    )
    parser.add_argument(
        "--no-browser",
        action="store_true",
        help="Do not open the default browser after startup.",
    )
    parser.add_argument(
        "--wait-timeout",
        type=int,
        default=WAIT_TIMEOUT_SECONDS,
        help=f"Seconds to wait for the app to become ready. Default: {WAIT_TIMEOUT_SECONDS}.",
    )
    return parser.parse_args()


def main() -> int:
    args = parse_args()

    if not docker_available():
        print("Docker is not available. Please install/start Docker and retry.", file=sys.stderr)
        return 1

    project_root = Path(__file__).resolve().parent
    frontend_dir = project_root / "frontend" / "web"
    if not frontend_dir.exists():
        print(f"Frontend directory not found: {frontend_dir}", file=sys.stderr)
        return 1

    app_url = f"http://127.0.0.1:{args.port}"

    print("Building Docker image...")
    run_command(["docker", "build", "-t", IMAGE_NAME, "."], cwd=frontend_dir, check=True)

    print("Stopping old container (if any)...")
    ensure_clean_container(CONTAINER_NAME)

    print("Starting container...")
    run_command(
        [
            "docker",
            "run",
            "--name",
            CONTAINER_NAME,
            "--detach",
            "--publish",
            f"{args.port}:{CONTAINER_PORT}",
            IMAGE_NAME,
        ],
        check=True,
    )

    print(f"Waiting for app readiness at {app_url}...")
    wait_for_http_ready(app_url, args.wait_timeout)
    print(f"Application is running: {app_url}")

    if not args.no_browser:
        print("Opening default browser...")
        webbrowser.open(app_url)

    print(f"Container name: {CONTAINER_NAME}")
    print(f"To stop: docker rm -f {CONTAINER_NAME}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
