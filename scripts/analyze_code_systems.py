#!/usr/bin/env python3
"""Analyze all code systems from Norwegian Health Directorate API"""

import urllib.request
import json
from collections import defaultdict

BASE_URL = "https://fat.kote.helsedirektoratet.no/api/code-systems"

CODE_SYSTEMS = [
    "ICD10",
    "ICPC2",
    "NKPK",
    "PHBU",
    "NORPAT",
    "ANATOMISK",
    "NLK",
    "PROVEMATERIALE",
    "UNDERSOKELSESMETODE",
    "TEKSTLIGERESULTATVERDIER"
]

def fetch_page(code_system, page_number, page_size=5000):
    """Fetch a single page from the API"""
    url = f"{BASE_URL}/{code_system}?includeInactive=true&pageSize={page_size}&pageNumber={page_number}"
    if code_system == "ICPC2":
        url += "&includeIcpc2b=true"
    with urllib.request.urlopen(url) as response:
        return json.loads(response.read().decode())

def fetch_all_codes(code_system):
    """Fetch all codes for a given code system"""
    print(f"\n{'='*60}")
    print(f"Analyzing: {code_system}")
    print(f"{'='*60}")

    # Fetch first page to get total
    first_page = fetch_page(code_system, 1)
    total_pages = first_page['totalPages']
    total_records = first_page['totalRecords']

    print(f"Total records: {total_records}")
    print(f"Total pages: {total_pages}")

    all_codes = first_page['data']

    # Fetch remaining pages
    for page in range(2, total_pages + 1):
        response = fetch_page(code_system, page)
        all_codes.extend(response['data'])
        if page % 5 == 0:
            print(f"Progress: {page}/{total_pages} pages")

    print(f"Fetched {len(all_codes)} records")
    return all_codes

def analyze_fields(codes, code_system):
    """Analyze field presence and types"""
    field_counts = defaultdict(int)
    field_types = defaultdict(set)
    total = len(codes)

    for code in codes:
        for key, value in code.items():
            if value is not None:
                field_counts[key] += 1
                field_types[key].add(type(value).__name__)

    print(f"\n{'='*60}")
    print(f"Field Analysis for {code_system}")
    print(f"{'='*60}")
    print(f"{'Field':<40} {'Present':<10} {'%':<8} {'Type'}")
    print(f"{'-'*40} {'-'*10} {'-'*8} {'-'*20}")

    # Sort by presence (most common first)
    sorted_fields = sorted(field_counts.items(), key=lambda x: x[1], reverse=True)

    required_fields = []
    optional_fields = []

    for field, count in sorted_fields:
        percentage = (count / total) * 100
        types = ', '.join(sorted(field_types[field]))
        print(f"{field:<40} {count:<10} {percentage:>6.2f}%  {types}")

        if count == total:
            required_fields.append((field, types))
        else:
            optional_fields.append((field, types, percentage))

    print(f"\n{'='*60}")
    print(f"Summary for {code_system}")
    print(f"{'='*60}")
    print(f"\nREQUIRED FIELDS ({len(required_fields)}):")
    for field, types in required_fields:
        print(f"  - {field}: {types}")

    print(f"\nOPTIONAL FIELDS ({len(optional_fields)}):")
    for field, types, pct in optional_fields:
        print(f"  - {field}: {types} ({pct:.2f}%)")

    return required_fields, optional_fields

def main():
    all_results = {}

    for code_system in CODE_SYSTEMS:
        try:
            codes = fetch_all_codes(code_system)
            required, optional = analyze_fields(codes, code_system)
            all_results[code_system] = {
                'total': len(codes),
                'required': required,
                'optional': optional,
                'sample': codes[0] if codes else None
            }
        except Exception as e:
            print(f"\nERROR analyzing {code_system}: {e}")
            continue

    # Print summary comparison
    print(f"\n\n{'='*80}")
    print(f"CROSS-SYSTEM COMPARISON")
    print(f"{'='*80}")
    print(f"{'System':<25} {'Records':<10} {'Required':<10} {'Optional'}")
    print(f"{'-'*25} {'-'*10} {'-'*10} {'-'*10}")

    for system, data in all_results.items():
        print(f"{system:<25} {data['total']:<10} {len(data['required']):<10} {len(data['optional'])}")

    # Print sample record for each system
    print(f"\n\n{'='*80}")
    print(f"SAMPLE RECORDS")
    print(f"{'='*80}")

    for system, data in all_results.items():
        if data['sample']:
            print(f"\n{system}:")
            print(json.dumps(data['sample'], indent=2, ensure_ascii=False))

if __name__ == "__main__":
    main()
