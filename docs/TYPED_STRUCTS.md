# Working with Typed Code System Structs

This API provides fully-typed Rust structs for all 10 Norwegian health code systems.

## Available Code Systems

The API supports 10 code systems, each with its own strongly-typed struct:

| Code System | Struct Name | Records | Description |
|------------|-------------|---------|-------------|
| ICD10 | `Icd10Code` | 22,413 | International Statistical Classification of Diseases |
| ICPC2 | `Icpc2Code` | 17,878 | International Classification of Primary Care (includes ICPC2b) |
| NKPK | `NkpkCode` | 13,159 | Norwegian Clinical Procedure Classification |
| PHBU | `PhbuCode` | 22,362 | Multiaxial Classification in Mental Health |
| NORPAT | `NorpatCode` | 8,841 | Norwegian Pathology Classification |
| ANATOMISK | `AnatomiskCode` | 333 | Anatomical Location |
| NLK | `NlkCode` | 11,396 | Norwegian Laboratory Code System |
| PROVEMATERIALE | `ProvematerialeCode` | 242 | Sample Material |
| UNDERSOKELSESMETODE | `UndersokelsesmetodeCode` | 99 | Examination Method |
| TEKSTLIGERESULTATVERDIER | `TekstligeresultatverdierCode` | 76 | Textual Result Values |

## API Storage

The API stores data as `serde_json::Value` for maximum flexibility and compatibility with OpenAPI/Swagger. However, all the typed structs are available for deserialization when you need type safety.

## Using Typed Structs

### Example 1: Deserialize ICD-10 codes to typed struct

```rust
use fat_rust::models::{Icd10Code, ApiResponse};

// Fetch from API
let response: ApiResponse = fetch_codes("ICD10").await?;

// Deserialize specific codes to typed struct
for code_value in response.data {
    let icd10_code: Icd10Code = serde_json::from_value(code_value)?;

    // Now you have full type safety and can access fields directly
    println!("Code: {}", icd10_code.code_value);
    println!("Name: {}", icd10_code.name_norwegian);

    // Optional fields are properly typed
    if let Some(inclusion) = icd10_code.inclusion {
        println!("Inclusion: {}", inclusion);
    }

    // Mutate fields as needed
    let mut mutable_code = icd10_code;
    mutable_code.name_norwegian = "Updated name".to_string();
}
```

### Example 2: Pattern matching with Code enum

```rust
use fat_rust::models::Code;

let code_value: serde_json::Value = fetch_single_code().await?;
let code: Code = Code::from_value(code_value)?;

match code {
    Code::Icd10(icd10) => {
        println!("ICD-10: {} - {}", icd10.code_value, icd10.name_norwegian);
        // Access ICD-10 specific fields like reportable_npr
        println!("Reportable: {}", icd10.reportable_npr);
    }
    Code::Icpc2(icpc2) => {
        println!("ICPC-2: {} - {}", icpc2.code_value, icpc2.name_norwegian);
        // Access ICPC-2 specific fields like is_enriched_code
        println!("Enriched: {}", icpc2.is_enriched_code);
    }
    Code::Nlk(nlk) => {
        println!("NLK: {} - {}", nlk.code_value, nlk.name_norwegian);
        // Access NLK specific optional fields
        if let Some(unit) = nlk.unit {
            println!("Unit: {}", unit);
        }
    }
    // ... handle other code systems
    _ => println!("Other code system"),
}
```

### Example 3: Working with specific code system directly

```rust
use fat_rust::models::AnatomiskCode;

// If you know you're working with ANATOMISK codes
let response: ApiResponse = fetch_codes("ANATOMISK").await?;

let anatomisk_codes: Vec<AnatomiskCode> = response.data
    .into_iter()
    .map(|v| serde_json::from_value(v))
    .collect::<Result<Vec<_>, _>>()?;

// Now you have a fully-typed vector
for code in anatomisk_codes {
    println!("{}: {}", code.code_value, code.name_norwegian);
    println!("Active: {}", code.active);

    // Optional fields
    if let Some(valid_to) = code.valid_to {
        println!("Valid until: {}", valid_to);
    }
}
```

### Example 4: Mutating codes

All structs have public fields and derive `Clone`, so you can mutate them freely:

```rust
use fat_rust::models::Icd10Code;

let mut code: Icd10Code = serde_json::from_value(code_value)?;

// Modify required fields
code.name_norwegian = "Updated Norwegian name".to_string();
code.active = false;

// Modify optional fields
code.text_max60 = Some("Short description".to_string());
code.notes = Some("Additional notes".to_string());

// Convert back to JSON if needed
let json_value = serde_json::to_value(&code)?;
```

## Field Types

Each code system has its own set of required and optional fields:

### Common Required Fields
Most code systems have these required fields:
- `code_value: String` - The code identifier
- `name_norwegian: String` - Norwegian name
- `active: bool` - Whether the code is active
- `status_change_date: String` - When status last changed
- `valid_from: String` - Valid from date

### System-Specific Fields

**ICD-10** has extensive fields including:
- `hierarchy_level: i32`, `path: Vec<String>`, `is_leaf_node: bool`
- `reportable_npr: bool`, `compact_code: String`, `parent_code: String`
- Optional: `reportable_npr_status`, `inclusion`, `exclusion`, `star_code`, etc.

**ICPC-2** has:
- `sort_index: i32`, `is_enriched_code: bool`, `non_enriched_index: i32`
- Optional: `name_english`, `more_info`

**NLK** has laboratory-specific fields:
- Optional: `subject_area`, `system`, `component`, `property_type`, `unit`

See `src/models.rs` for the complete field definitions for each code system.

## Benefits of Typed Structs

1. **Type Safety**: Compile-time guarantees that fields exist and have correct types
2. **Auto-completion**: IDEs can provide field suggestions
3. **Mutability**: All fields are public and mutable
4. **Validation**: Rust's type system ensures data integrity
5. **Documentation**: Each struct documents the expected schema
6. **Flexibility**: Can work with JSON when needed via `serde_json::Value`

## Best of Both Worlds

The API provides:
- **Runtime flexibility**: Stores data as JSON for maximum compatibility
- **Compile-time safety**: Typed structs available when you need them
- **OpenAPI compatibility**: Works seamlessly with Swagger/OpenAPI tools
- **Lazy loading**: Each code system loads on first request
- **Performance**: In-memory caching with parallel fetching
