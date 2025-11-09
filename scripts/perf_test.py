#!/usr/bin/env python3
"""
Performance probe for the FAT Rust proxy.

Assumes the API is running locally on http://localhost:3000.
Requires the `requests` package (`pip install requests`).
"""

from __future__ import annotations

import time
from dataclasses import dataclass, field
from typing import Dict, List, Optional, Tuple

import requests

BASE_URL = "http://localhost:3000/api"
API_DEFAULT_MAX_PAGE_SIZE = 5000
PAGE_SIZES = [500, 1000, 2000, 5000, 10_000, 20_000]
INCLUDE_INACTIVE_OPTIONS = [False, True]


@dataclass
class CodeSystemTest:
    label: str
    path: str
    include_icpc2b: Optional[bool] = None


CODE_SYSTEMS: List[CodeSystemTest] = [
    CodeSystemTest("ICD-10", "icd10"),
    CodeSystemTest("ICPC-2", "icpc2", include_icpc2b=False),
    CodeSystemTest("ICPC-2 (ICPC2b)", "icpc2", include_icpc2b=True),
    CodeSystemTest("NKPK", "nkpk"),
    CodeSystemTest("PHBU", "phbu"),
    CodeSystemTest("NORPAT", "norpat"),
    CodeSystemTest("ANATOMISK", "anatomisk"),
    CodeSystemTest("NLK", "nlk"),
    CodeSystemTest("PROVEMATERIALE", "provemateriale"),
    CodeSystemTest("UNDERSOKELSESMETODE", "undersokelsesmetode"),
    CodeSystemTest("TEKSTLIGERESULTATVERDIER", "tekstligeresultatverdier"),
]


@dataclass
class ModeResult:
    time_s: float = 0.0
    total_records: int = 0
    total_bytes: int = 0
    page_size_stats: Dict[int, Dict[str, float]] = field(default_factory=dict)


@dataclass
class PerfResult:
    warmup_ms: float = 0.0
    modes: Dict[str, ModeResult] = field(
        default_factory=lambda: {"active": ModeResult(), "inactive": ModeResult()}
    )


def timed_request(path: str, params: Dict[str, str]) -> Tuple[dict, float, int]:
    url = f"{BASE_URL}/{path}"
    last_error = None
    for attempt in range(5):
        start = time.perf_counter()
        try:
            response = requests.get(url, params=params, timeout=60)
            duration = time.perf_counter() - start
            if response.status_code == 503:
                time.sleep(0.5 * (attempt + 1))
                continue
            response.raise_for_status()
            return response.json(), duration, len(response.content)
        except requests.RequestException as exc:
            last_error = exc
            time.sleep(0.5 * (attempt + 1))
    raise RuntimeError(f"Failed to fetch {url} with params {params}: {last_error}") from last_error


def warm_cache(test: CodeSystemTest) -> float:
    params = {
        "page_size": "1",
        "page_number": "1",
        "include_inactive": "false",
    }
    if test.include_icpc2b is not None:
        params["include_icpc2b"] = str(test.include_icpc2b).lower()
    _, duration, _ = timed_request(test.path, params)
    return duration * 1000


def fetch_full_dataset(
    test: CodeSystemTest,
    page_size: int,
    include_inactive: bool,
    include_icpc2b_override: Optional[bool] = None,
) -> Tuple[float, int, int, int, int]:
    page = 1
    total_pages: Optional[int] = None
    elapsed_total = 0.0
    total_items = 0
    total_bytes = 0
    min_bytes: Optional[int] = None
    max_bytes = 0

    params = {
        "page_size": str(page_size),
        "include_inactive": str(include_inactive).lower(),
    }
    if page_size > API_DEFAULT_MAX_PAGE_SIZE:
        params["allow_large_page_size"] = "true"
    include_icpc2b = (
        include_icpc2b_override
        if include_icpc2b_override is not None
        else test.include_icpc2b
    )
    if include_icpc2b is not None:
        params["include_icpc2b"] = str(include_icpc2b).lower()

    while total_pages is None or page <= total_pages:
        params["page_number"] = str(page)
        data, duration, content_len = timed_request(test.path, params)
        elapsed_total += duration
        total_items += len(data.get("data", []))
        total_bytes += content_len
        if min_bytes is None or content_len < min_bytes:
            min_bytes = content_len
        if content_len > max_bytes:
            max_bytes = content_len
        total_pages = data.get("totalPages", 0)
        page += 1

    return elapsed_total, total_items, total_bytes, min_bytes or 0, max_bytes


def format_seconds(value: float) -> str:
    return f"{value:.2f}"


def format_millis(value: float) -> str:
    return f"{value:.1f}"


def format_count(value: int) -> str:
    return f"{value:,}"


def format_megabytes(value: int) -> str:
    if value == 0:
        return "0.00"
    return f"{value / (1024 * 1024):.2f}"


def run_performance_suite() -> Dict[str, PerfResult]:
    results: Dict[str, PerfResult] = {}

    for test in CODE_SYSTEMS:
        print(f"\n=== {test.label} ===")
        warmup_ms = warm_cache(test)
        result = PerfResult(warmup_ms=warmup_ms)
        print(f"Warmup: {format_millis(warmup_ms)} ms")

        for include_inactive in INCLUDE_INACTIVE_OPTIONS:
            mode_label = "inactive" if include_inactive else "active"
            total_duration = 0.0
            mode_result = result.modes[mode_label]
            for page_size in PAGE_SIZES:
                print(
                    f"  Fetching page size {page_size:,} "
                    f"(includeInactive={include_inactive})..."
                )
                duration, total_items, total_bytes, min_bytes, max_bytes = fetch_full_dataset(
                    test, page_size, include_inactive
                )
                total_duration += duration
                if mode_result.total_records == 0:
                    mode_result.total_records = total_items
                    mode_result.total_bytes = total_bytes
                mode_result.page_size_stats[page_size] = {
                    "min_kb": min_bytes / 1024,
                    "max_kb": max_bytes / 1024,
                }
            mode_result.time_s = total_duration

        results[test.label] = result

    return results


def print_summary(results: Dict[str, PerfResult]) -> None:
    headers = [
        "Code System",
        "Warmup (ms)",
        "Active Time (s)",
        "Active Records",
        "Active Size (MB)",
        "Inactive Time (s)",
        "Inactive Records",
        "Inactive Size (MB)",
    ]
    widths = [25, 15, 16, 17, 18, 17, 19, 19]
    row_fmt = "{:<25}{:<15}{:<16}{:<17}{:<18}{:<17}{:<19}{:<19}"
    print("\nSummary\n" + "-" * sum(widths))
    print(row_fmt.format(*headers))
    print("-" * sum(widths))
    for label, result in results.items():
        active = result.modes["active"]
        inactive = result.modes["inactive"]
        print(
            row_fmt.format(
                label,
                format_millis(result.warmup_ms),
                format_seconds(active.time_s),
                format_count(active.total_records),
                format_megabytes(active.total_bytes),
                format_seconds(inactive.time_s),
                format_count(inactive.total_records),
                format_megabytes(inactive.total_bytes),
            )
        )


def print_page_size_stats(results: Dict[str, PerfResult]) -> None:
    print("\nPage Size Content Length Ranges (KB)")
    for label, result in results.items():
        print(f"\n{label}")
        for mode_label in ("active", "inactive"):
            mode_result = result.modes[mode_label]
            if not mode_result.page_size_stats:
                continue
            print(f"  {mode_label.capitalize()}:")
            for page_size in sorted(mode_result.page_size_stats):
                stats = mode_result.page_size_stats[page_size]
                print(
                    f"    page_size={page_size:>6}: "
                    f"min={stats['min_kb']:.1f} KB, max={stats['max_kb']:.1f} KB"
                )


def main() -> None:
    results = run_performance_suite()
    print_summary(results)
    print_page_size_stats(results)


if __name__ == "__main__":
    main()
