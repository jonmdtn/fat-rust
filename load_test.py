#!/usr/bin/env python3
"""
High-concurrency load tester for the FAT Rust proxy.

Focuses on ICD-10 and ICPC-2 endpoints with randomized pagination,
large page sizes, and toggled filters to stress cache and request
handling. Designed to observe behavior when the service runs with
minimal resources.

Requirements:
    pip install httpx psutil (psutil optional, only if --pid specified)

Usage example:
    python load_test.py --duration 120 --concurrency 40 --pid 12345
"""

from __future__ import annotations

import argparse
import asyncio
import random
import statistics
import time
from dataclasses import dataclass, field
import re
from typing import Dict, List, Optional, Tuple

import httpx

try:
    import psutil  # type: ignore
except ImportError:  # pragma: no cover - psutil is optional
    psutil = None

BASE_URL = "http://127.0.0.1:3000/api"
CODE_SYSTEMS = [
    ("icd10", False),
    ("icpc2", False),
    ("icpc2", True),  # ICPC2b variant
]
DEFAULT_MAX_PAGE_SIZE = 5000
DEFAULT_PAGE_SIZES = [100, 250, 500, 2000, 5000, 10_000, 20_000]


@dataclass
class Metrics:
    latencies: List[float] = field(default_factory=list)
    successes: int = 0
    failures: int = 0
    bytes_received: int = 0
    status_codes: Dict[int, int] = field(default_factory=dict)
    error_samples: Dict[int, List[str]] = field(default_factory=dict)
    error_messages: Dict[Tuple[int, str], int] = field(default_factory=dict)

    def record_success(self, status_code: int, latency: float, content_len: int) -> None:
        self.status_codes[status_code] = self.status_codes.get(status_code, 0) + 1
        self.successes += 1
        self.latencies.append(latency)
        self.bytes_received += content_len

    def record_failure(
        self,
        status_code: int,
        latency: float,
        content_len: int,
        params: Dict[str, str],
        message: str,
    ) -> None:
        self.status_codes[status_code] = self.status_codes.get(status_code, 0) + 1
        self.failures += 1
        key = (status_code, message)
        self.error_messages[key] = self.error_messages.get(key, 0) + 1
        samples = self.error_samples.setdefault(status_code, [])
        if len(samples) < 5:
            param_str = ", ".join(f"{k}={v}" for k, v in sorted(params.items()))
            samples.append(f"[{param_str}] -> {message}")

async def load_worker(
    client: httpx.AsyncClient,
    code_system: str,
    include_icpc2b: bool,
    stop_time: float,
    metrics: Metrics,
    page_sizes: List[int],
    stop_event: asyncio.Event,
) -> None:
    while not stop_event.is_set() and time.perf_counter() < stop_time:
        if not page_sizes:
            await asyncio.sleep(0.05)
            continue
        page_size = random.choice(page_sizes)
        # Pick odd page numbers including invalid ones to exercise validation paths
        page_number = random.choice(
            [1, 2, 5, 10, 25, 100, 0, random.randint(150, 500)]
        )
        include_inactive = random.choice([True, False])
        params = {
            "page_size": str(page_size),
            "page_number": str(page_number),
            "include_inactive": str(include_inactive).lower(),
        }
        if page_size > DEFAULT_MAX_PAGE_SIZE:
            params["allow_large_page_size"] = "true"
        if code_system == "icpc2":
            params["include_icpc2b"] = str(include_icpc2b).lower()

        start = time.perf_counter()
        try:
            response = await client.get(f"{BASE_URL}/{code_system}", params=params)
        except httpx.HTTPError:
            metrics.failures += 1
            await asyncio.sleep(random.uniform(0.01, 0.1))
            continue
        latency = time.perf_counter() - start
        content_len = len(response.content)
        if 200 <= response.status_code < 300:
            metrics.record_success(response.status_code, latency, content_len)
        else:
            body = response.text.replace("\n", " ")
            metrics.record_failure(
                response.status_code,
                latency,
                content_len,
                dict(params),
                body[:200],
            )
        await asyncio.sleep(random.uniform(0.01, 0.1))


async def monitor_memory(pid: int, interval: float, stop_event: asyncio.Event) -> List[int]:
    if psutil is None:
        raise RuntimeError("psutil is required for memory monitoring. pip install psutil")
    process = psutil.Process(pid)
    samples: List[int] = []
    while not stop_event.is_set():
        try:
            samples.append(process.memory_info().rss)
        except psutil.Error:
            break
        await asyncio.sleep(interval)
    return samples


MEMORY_RE = re.compile(r"([\d\.]+)\s*([KMG]?i?)B", re.IGNORECASE)


def parse_mem_usage(value: str) -> Optional[int]:
    """
    Parse docker stats memory string like "123MiB / 2GiB".
    Returns bytes or None if parsing fails.
    """
    part = value.split("/", 1)[0].strip()
    match = MEMORY_RE.match(part)
    if not match:
        return None
    number, unit = match.groups()
    multiplier = {
        "b": 1,
        "kib": 1024,
        "kb": 1000,
        "mib": 1024 ** 2,
        "mb": 1000 ** 2,
        "gib": 1024 ** 3,
        "gb": 1000 ** 3,
        "": 1,
    }.get(unit.lower(), None)
    if multiplier is None:
        return None
    return int(float(number) * multiplier)


async def monitor_docker_container(
    container: Optional[str], interval: float, stop_event: asyncio.Event
) -> Tuple[List[int], Optional[str]]:
    container_name = container or await autodetect_container()
    if not container_name:
        print(
            "No running container with prefix 'fat-rust' detected; "
            "skipping Docker memory sampling."
        )
        return [], None
    samples: List[int] = []
    while not stop_event.is_set():
        try:
            proc = await asyncio.create_subprocess_exec(
                "docker",
                "stats",
                container_name,
                "--no-stream",
                "--format",
                "{{.MemUsage}}",
                stdout=asyncio.subprocess.PIPE,
                stderr=asyncio.subprocess.PIPE,
            )
            stdout, _ = await proc.communicate()
            if proc.returncode == 0:
                text = stdout.decode().strip()
                mem = parse_mem_usage(text)
                if mem is not None:
                    samples.append(mem)
        except FileNotFoundError:
            raise RuntimeError(
                "docker CLI not found. Install Docker or omit --docker-container."
            ) from None
        except Exception:
            break
        await asyncio.sleep(interval)
    return samples, container_name


async def autodetect_container(prefix: str = "fat-rust") -> Optional[str]:
    try:
        proc = await asyncio.create_subprocess_exec(
            "docker",
            "ps",
            "--format",
            "{{.Names}}",
            stdout=asyncio.subprocess.PIPE,
            stderr=asyncio.subprocess.PIPE,
        )
    except FileNotFoundError:
        print("docker CLI not found; cannot auto-detect containers.")
        return None
    stdout, _ = await proc.communicate()
    if proc.returncode != 0:
        return None
    for line in stdout.decode().splitlines():
        name = line.strip()
        if name.startswith(prefix):
            return name
    return None


def summarize_metrics(label: str, metrics: Metrics) -> None:
    total_requests = metrics.successes + metrics.failures
    if metrics.latencies:
        p50 = statistics.median(metrics.latencies)
        p95 = statistics.quantiles(metrics.latencies, n=100)[94]
        max_latency = max(metrics.latencies)
    else:
        p50 = p95 = max_latency = 0.0
    print(f"\n=== {label} ===")
    print(f"Total requests: {total_requests:,}")
    print(f"Successes: {metrics.successes:,}  Failures: {metrics.failures:,}")
    print(f"Bytes received: {metrics.bytes_received / (1024 * 1024):.2f} MB")
    print(f"Latency p50: {p50*1000:.1f} ms  p95: {p95*1000:.1f} ms  max: {max_latency*1000:.1f} ms")
    print("Status codes:")
    for status, count in sorted(metrics.status_codes.items()):
        print(f"  {status}: {count:,}")
    if metrics.error_samples:
        print("Sample error parameters:")
        for status, samples in metrics.error_samples.items():
            for sample in samples:
                print(f"  {status}: {sample}")
    if metrics.error_messages:
        grouped: Dict[int, List[Tuple[str, int]]] = {}
        for (status, message), count in metrics.error_messages.items():
            grouped.setdefault(status, []).append((message, count))
        print("Error message breakdown:")
        for status, entries in grouped.items():
            entries.sort(key=lambda x: x[1], reverse=True)
            print(f"  Status {status}:")
            for message, count in entries[:3]:
                print(f"    {count}x -> {message}")


async def run_load_test(args: argparse.Namespace) -> None:
    stop_time = time.perf_counter() + args.duration
    metrics_map: Dict[str, Metrics] = {
        label: Metrics() for label in ["ICD-10", "ICPC-2", "ICPC-2 (ICPC2b)"]
    }
    stop_event = asyncio.Event()
    memory_task: Optional[asyncio.Task[List[int]]] = None

    async with httpx.AsyncClient(timeout=args.timeout) as client:
        workers = []
        page_sizes = [size for size in DEFAULT_PAGE_SIZES if size <= args.max_page_size]
        if not page_sizes:
            page_sizes = [args.max_page_size]
        for (code_system, include_icpc2b), label in zip(
            CODE_SYSTEMS, metrics_map.keys()
        ):
            for _ in range(args.concurrency):
                workers.append(
                    asyncio.create_task(
                        load_worker(
                            client,
                            code_system,
                            include_icpc2b,
                            stop_time,
                            metrics_map[label],
                            page_sizes,
                            stop_event,
                        )
                    )
                )
        if args.pid:
            if psutil is None:
                raise RuntimeError("psutil is required when --pid is provided")
            memory_task = asyncio.create_task(
                monitor_memory(args.pid, args.mem_interval, stop_event)
            )
        elif args.docker_monitor:
            memory_task = asyncio.create_task(
                monitor_docker_container(args.docker_container, args.mem_interval, stop_event)
            )

        await asyncio.sleep(args.duration)
        stop_event.set()
        results = await asyncio.gather(*workers, return_exceptions=True)
        worker_errors = [r for r in results if isinstance(r, Exception)]
        if worker_errors:
            print("Worker errors encountered:")
            for err in worker_errors[:5]:
                print(f"  {err!r}")

    for label, metrics in metrics_map.items():
        summarize_metrics(label, metrics)

    if memory_task:
        result = await memory_task
        if args.docker_monitor:
            samples, container_name = result
        else:
            samples = result
            container_name = None
        if samples:
            peak = max(samples)
            avg = sum(samples) / len(samples)
            source = (
                f"PID {args.pid}"
                if args.pid
                else f"container {container_name or args.docker_container}"
            )
            print(
                f"\nMemory usage for {source}: "
                f"avg={avg / (1024 * 1024):.1f} MB, "
                f"peak={peak / (1024 * 1024):.1f} MB, "
                f"samples={len(samples)}"
            )


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(description="FAT Rust load tester")
    parser.add_argument("--duration", type=int, default=60, help="Test duration in seconds")
    parser.add_argument(
        "--concurrency",
        type=int,
        default=20,
        help="Concurrent workers per code system variant",
    )
    parser.add_argument(
        "--timeout",
        type=float,
        default=30.0,
        help="HTTP request timeout in seconds",
    )
    parser.add_argument(
        "--pid",
        type=int,
        help="Process ID to sample RSS memory usage (requires psutil)",
    )
    parser.add_argument(
        "--docker-container",
        help="Docker container name/ID to sample memory via `docker stats`",
    )
    parser.add_argument(
        "--docker-monitor",
        action="store_true",
        help="Enable Docker memory sampling (auto-detect container starting "
        "with 'fat-rust' if --docker-container is omitted).",
    )
    parser.add_argument(
        "--max-page-size",
        type=int,
        default=20_000,
        help="Maximum page size to exercise in load test",
    )
    parser.add_argument(
        "--mem-interval",
        type=float,
        default=1.0,
        help="Memory sampling interval in seconds",
    )
    args = parser.parse_args()
    if args.docker_container and not args.docker_monitor:
        args.docker_monitor = True
    return args


def main() -> None:
    args = parse_args()
    asyncio.run(run_load_test(args))


if __name__ == "__main__":
    main()
