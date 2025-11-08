#!/usr/bin/env python3

import json
from collections import defaultdict
import sys
import urllib.request
import urllib.parse

BASE_URL = "https://fat.kote.helsedirektoratet.no/api/code-systems/ICD10"
MAX_PAGE_SIZE = 5000

def fetch_page(page_number, page_size=MAX_PAGE_SIZE):
    """Fetch a single page from the API"""
    params = urllib.parse.urlencode({
        'includeInactive': 'true',
        'pageSize': page_size,
        'pageNumber': page_number
    })
    url = f"{BASE_URL}?{params}"
    print(f"Fetching page {page_number}...", file=sys.stderr)

    with urllib.request.urlopen(url) as response:
        data = response.read()
        return json.loads(data)

def analyze_fields(obj, path="", field_stats=None, total_objects=None):
    """Recursively analyze all fields in an object"""
    if field_stats is None:
        field_stats = defaultdict(lambda: {"count": 0, "null_count": 0, "types": set(), "examples": []})

    if isinstance(obj, dict):
        for key, value in obj.items():
            field_path = f"{path}.{key}" if path else key

            field_stats[field_path]["count"] += 1

            if value is None:
                field_stats[field_path]["null_count"] += 1
                field_stats[field_path]["types"].add("null")
            else:
                value_type = type(value).__name__
                field_stats[field_path]["types"].add(value_type)

                # Store examples (up to 3)
                if len(field_stats[field_path]["examples"]) < 3:
                    field_stats[field_path]["examples"].append(str(value)[:100])

                # Recursively analyze nested objects
                if isinstance(value, dict):
                    analyze_fields(value, field_path, field_stats, total_objects)
                elif isinstance(value, list) and value and isinstance(value[0], dict):
                    # Analyze first item in array as example
                    analyze_fields(value[0], f"{field_path}[]", field_stats, total_objects)

    return field_stats

def main():
    print("Starting API analysis...", file=sys.stderr)

    # Fetch first page to get total info
    first_page = fetch_page(1)
    total_pages = first_page["totalPages"]
    total_records = first_page["totalRecords"]

    print(f"Total pages: {total_pages}", file=sys.stderr)
    print(f"Total records: {total_records}", file=sys.stderr)

    all_records = []
    field_stats = defaultdict(lambda: {"count": 0, "null_count": 0, "types": set(), "examples": []})

    # Fetch all pages
    for page_num in range(1, total_pages + 1):
        page_data = fetch_page(page_num)
        all_records.extend(page_data["data"])

        # Analyze records from this page
        for record in page_data["data"]:
            analyze_fields(record, "", field_stats, total_records)

        if page_num % 10 == 0:
            print(f"Progress: {page_num}/{total_pages} pages ({len(all_records)} records)", file=sys.stderr)

    print(f"\nTotal records collected: {len(all_records)}", file=sys.stderr)

    # Print analysis
    print("\n=== FIELD ANALYSIS ===\n")

    sorted_fields = sorted(field_stats.items())

    for field_path, stats in sorted_fields:
        # Skip nested object analysis for now
        if '[]' in field_path or field_path.count('.') > 1:
            continue

        presence_pct = (stats["count"] / total_records) * 100
        is_required = stats["count"] == total_records and stats["null_count"] == 0

        print(f"Field: {field_path}")
        print(f"  Present: {stats['count']}/{total_records} ({presence_pct:.2f}%)")

        if stats["null_count"] > 0:
            print(f"  Null: {stats['null_count']}")

        types_str = ", ".join(sorted(stats["types"]))
        print(f"  Types: {types_str}")
        print(f"  Required: {'YES' if is_required else 'NO (Option<T>)'}")

        if stats["examples"]:
            print(f"  Examples: {stats['examples'][:2]}")

        print()

    # Generate Rust struct
    print("\n=== RUST STRUCT RECOMMENDATION ===\n")
    print("#[derive(Debug, Deserialize, Serialize, Clone)]")
    print("#[serde(rename_all = \"camelCase\")]")
    print("pub struct IcdCode {")

    root_fields = [(k, v) for k, v in sorted_fields if '.' not in k and '[]' not in k]

    for field_path, stats in root_fields:
        is_required = stats["count"] == total_records and stats["null_count"] == 0

        # Determine Rust type
        types = stats["types"] - {"null"}
        if "str" in types:
            rust_type = "String"
        elif "bool" in types:
            rust_type = "bool"
        elif "int" in types:
            rust_type = "i32"
        elif "list" in types:
            rust_type = "Vec<String>"
        elif "dict" in types:
            # Check if it's a known nested object
            rust_type = field_path.replace("_", "").title().replace("Status", "Status")
            if field_path == "reportableNprStatus":
                rust_type = "ReportableNprStatus"
        else:
            rust_type = "String"

        field_name = field_path.replace('-', '_')

        if is_required:
            print(f"    pub {field_name}: {rust_type},")
        else:
            print(f"    pub {field_name}: Option<{rust_type}>,")

    print("}")

    # Check for nested objects
    print("\n=== NESTED OBJECTS FOUND ===\n")
    nested = [k for k in field_stats.keys() if '.' in k and not '[]' in k]
    if nested:
        nested_objects = {}
        for field_path in nested:
            parent = field_path.split('.')[0]
            child = '.'.join(field_path.split('.')[1:])
            if parent not in nested_objects:
                nested_objects[parent] = []
            if '.' not in child:  # Only direct children
                nested_objects[parent].append((child, field_stats[field_path]))

        for obj_name, fields in nested_objects.items():
            parent_count = field_stats[obj_name]["count"]
            print(f"\n{obj_name} (appears in {parent_count} records):")
            for field_name, stats in sorted(fields):
                is_req = stats["count"] == parent_count and stats["null_count"] == 0
                types_str = ", ".join(sorted(stats["types"] - {"null"}))
                print(f"  {field_name}: {types_str} - {'required' if is_req else 'optional'}")

if __name__ == "__main__":
    main()
