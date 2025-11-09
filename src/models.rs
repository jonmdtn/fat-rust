use poem_openapi::Object;
use serde::{Deserialize, Serialize};

// ============================================================================
// Common Types
// ============================================================================

/// Status information for NPR reporting
#[derive(Debug, Clone, Deserialize, Serialize, Object)]
#[serde(rename_all = "camelCase")]
#[oai(rename_all = "camelCase")]
pub struct ReportableNprStatus {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub valid_from: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub valid_to: Option<String>,
}

// ============================================================================
// Code System Structs
// ============================================================================

/// ICD-10: International Statistical Classification of Diseases
#[derive(Debug, Clone, Deserialize, Serialize, Object)]
#[serde(rename_all = "camelCase")]
#[oai(rename_all = "camelCase")]
pub struct Icd10Code {
    pub code_value: String,
    pub name_norwegian: String,
    pub active: bool,
    pub status_change_date: String,
    pub hierarchy_level: i32,
    pub path: Vec<String>,
    pub is_leaf_node: bool,
    pub reportable_npr: bool,
    pub compact_code: String,
    pub parent_code: String,
    pub valid_from: String,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub reportable_npr_status: Option<ReportableNprStatus>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_max60: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub additional_code: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inclusion: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub non_specific_code: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exclusion: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub star_code: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gender_specific_code: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub valid_to: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub swordcodes: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub definition: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code_tip: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub additional_atc_code_recommended: Option<bool>,
}

/// ICPC-2: International Classification of Primary Care
#[derive(Debug, Clone, Deserialize, Serialize, Object)]
#[serde(rename_all = "camelCase")]
#[oai(rename_all = "camelCase")]
pub struct Icpc2Code {
    pub code_value: String,
    pub name_norwegian: String,
    pub active: bool,
    pub status_change_date: String,
    pub hierarchy_level: i32,
    pub path: Vec<String>,
    pub sort_index: i32,
    pub is_leaf_node: bool,
    pub valid_from: String,
    pub is_enriched_code: bool,
    pub non_enriched_index: i32,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_english: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_max60: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub more_info: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inclusion: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exclusion: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub valid_to: Option<String>,
}

/// NKPK: Norwegian Clinical Procedure Classification
#[derive(Debug, Clone, Deserialize, Serialize, Object)]
#[serde(rename_all = "camelCase")]
#[oai(rename_all = "camelCase")]
pub struct NkpkCode {
    pub code_value: String,
    pub active: bool,
    pub status_change_date: String,
    pub hierarchy_level: i32,
    pub path: Vec<String>,
    pub is_leaf_node: bool,
    pub valid_from: String,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_norwegian: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_code_system: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_max60: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub valid_to: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inclusion: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exclusion: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gender_specific_code: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub additional_code: Option<bool>,
}

/// PHBU: Multiaxial Classification in Mental Health for Children and Youth
#[derive(Debug, Clone, Deserialize, Serialize, Object)]
#[serde(rename_all = "camelCase")]
#[oai(rename_all = "camelCase")]
pub struct PhbuCode {
    pub code_value: String,
    pub active: bool,
    pub status_change_date: String,
    pub hierarchy_level: i32,
    pub path: Vec<String>,
    pub is_leaf_node: bool,
    pub reportable_npr: bool,
    pub compact_code: String,
    pub valid_from: String,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_norwegian: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reportable_npr_status: Option<ReportableNprStatus>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_code: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_max60: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub additional_code: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inclusion: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub non_specific_code: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exclusion: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gender_specific_code: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub valid_to: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub star_code: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub definition: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub swordcodes: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code_tip: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub additional_atc_code_recommended: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subterm: Option<String>,
}

/// NORPAT: Norwegian Pathology Classification with Activity Codes
#[derive(Debug, Clone, Deserialize, Serialize, Object)]
#[serde(rename_all = "camelCase")]
#[oai(rename_all = "camelCase")]
pub struct NorpatCode {
    pub code_value: String,
    pub active: bool,
    pub status_change_date: String,
    pub hierarchy_level: i32,
    pub path: Vec<String>,
    pub is_leaf_node: bool,
    pub valid_from: String,
    pub is_apat: bool,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_norwegian: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub valid_to: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub replaced_by: Option<String>,
}

/// ANATOMISK: Anatomical Location
#[derive(Debug, Clone, Deserialize, Serialize, Object)]
#[serde(rename_all = "camelCase")]
#[oai(rename_all = "camelCase")]
pub struct AnatomiskCode {
    pub code_value: String,
    pub name_norwegian: String,
    pub active: bool,
    pub status_change_date: String,
    pub valid_from: String,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub valid_to: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_change_date: Option<String>,
}

/// NLK: Norwegian Laboratory Code System
#[derive(Debug, Clone, Deserialize, Serialize, Object)]
#[serde(rename_all = "camelCase")]
#[oai(rename_all = "camelCase")]
pub struct NlkCode {
    pub code_value: String,
    pub name_norwegian: String,
    pub active: bool,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub status_change_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub valid_from: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject_area: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub system: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub short_definition: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub component: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub property_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_change_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub property_type_specification: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub component_specification: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub system_specification: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub valid_to: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub replaced_by: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub secondary_subject_area: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_english: Option<String>,
}

/// PROVEMATERIALE: Sample Material
#[derive(Debug, Clone, Deserialize, Serialize, Object)]
#[serde(rename_all = "camelCase")]
#[oai(rename_all = "camelCase")]
pub struct ProvematerialeCode {
    pub code_value: String,
    pub name_norwegian: String,
    pub active: bool,
    pub status_change_date: String,
    pub valid_from: String,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_change_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub valid_to: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub replaced_by: Option<String>,
}

/// UNDERSOKELSESMETODE: Examination Method
#[derive(Debug, Clone, Deserialize, Serialize, Object)]
#[serde(rename_all = "camelCase")]
#[oai(rename_all = "camelCase")]
pub struct UndersokelsesmetodeCode {
    pub code_value: String,
    pub name_norwegian: String,
    pub active: bool,
    pub status_change_date: String,
    pub valid_from: String,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_change_date: Option<String>,
}

/// TEKSTLIGERESULTATVERDIER: Textual Result Values
#[derive(Debug, Clone, Deserialize, Serialize, Object)]
#[serde(rename_all = "camelCase")]
#[oai(rename_all = "camelCase")]
pub struct TekstligeresultatverdierCode {
    pub code_value: String,
    pub name_norwegian: String,
    pub active: bool,
    pub status_change_date: String,
    pub valid_from: String,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_change_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub valid_to: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub replaced_by: Option<String>,
}

// ============================================================================
// Code Enum - Holds any code system type
// ============================================================================

/// Unified enum for all code system types
/// Use this for pattern matching when you need to work with specific code types
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(untagged)]
pub enum Code {
    Icd10(Icd10Code),
    Icpc2(Icpc2Code),
    Nkpk(NkpkCode),
    Phbu(PhbuCode),
    Norpat(NorpatCode),
    Anatomisk(AnatomiskCode),
    Nlk(NlkCode),
    Provemateriale(ProvematerialeCode),
    Undersokelsesmetode(UndersokelsesmetodeCode),
    Tekstligeresultatverdier(TekstligeresultatverdierCode),
}

impl Code {
    /// Convert to JSON Value for API responses
    pub fn to_value(&self) -> serde_json::Value {
        serde_json::to_value(self).expect("Failed to serialize code")
    }

    /// Parse from JSON Value
    pub fn from_value(value: serde_json::Value) -> Result<Self, serde_json::Error> {
        serde_json::from_value(value)
    }

    pub fn is_active(&self) -> bool {
        match self {
            Code::Icd10(code) => code.active,
            Code::Icpc2(code) => code.active,
            Code::Nkpk(code) => code.active,
            Code::Phbu(code) => code.active,
            Code::Norpat(code) => code.active,
            Code::Anatomisk(code) => code.active,
            Code::Nlk(code) => code.active,
            Code::Provemateriale(code) => code.active,
            Code::Undersokelsesmetode(code) => code.active,
            Code::Tekstligeresultatverdier(code) => code.active,
        }
    }

    pub fn is_icpc2_enriched(&self) -> Option<bool> {
        match self {
            Code::Icpc2(code) => Some(code.is_enriched_code),
            _ => None,
        }
    }
}

// ============================================================================
// API Response
// ============================================================================

/// Response from code systems API
/// Uses serde_json::Value for flexibility with OpenAPI
#[derive(Debug, Object, Deserialize, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
#[oai(rename_all = "camelCase")]
pub struct ApiResponse {
    /// List of codes (as JSON values for OpenAPI compatibility)
    pub data: Vec<serde_json::Value>,
    /// Total number of pages available
    pub total_pages: u32,
    /// Total number of records
    pub total_records: u32,
    /// Current page number
    pub page_number: u32,
    /// Current page size
    pub page_size: u32,
    /// Whether the request succeeded
    pub succeeded: bool,
}

// ============================================================================
// Code System Enum
// ============================================================================

/// Supported code systems
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CodeSystem {
    ICD10,
    ICPC2,
    NKPK,
    PHBU,
    NORPAT,
    ANATOMISK,
    NLK,
    PROVEMATERIALE,
    UNDERSOKELSESMETODE,
    TEKSTLIGERESULTATVERDIER,
}

impl CodeSystem {
    pub fn deserialize_records(
        &self,
        values: Vec<serde_json::Value>,
    ) -> Result<Vec<Code>, serde_json::Error> {
        values
            .into_iter()
            .map(|value| self.deserialize_single(value))
            .collect()
    }

    pub fn to_value_vec(&self, slice: &[Code]) -> Vec<serde_json::Value> {
        slice.iter().map(Code::to_value).collect()
    }

    fn deserialize_single(&self, value: serde_json::Value) -> Result<Code, serde_json::Error> {
        match self {
            Self::ICD10 => serde_json::from_value(value).map(Code::Icd10),
            Self::ICPC2 => serde_json::from_value(value).map(Code::Icpc2),
            Self::NKPK => serde_json::from_value(value).map(Code::Nkpk),
            Self::PHBU => serde_json::from_value(value).map(Code::Phbu),
            Self::NORPAT => serde_json::from_value(value).map(Code::Norpat),
            Self::ANATOMISK => serde_json::from_value(value).map(Code::Anatomisk),
            Self::NLK => serde_json::from_value(value).map(Code::Nlk),
            Self::PROVEMATERIALE => serde_json::from_value(value).map(Code::Provemateriale),
            Self::UNDERSOKELSESMETODE => {
                serde_json::from_value(value).map(Code::Undersokelsesmetode)
            }
            Self::TEKSTLIGERESULTATVERDIER => {
                serde_json::from_value(value).map(Code::Tekstligeresultatverdier)
            }
        }
    }

    /// Parse code system from string
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_uppercase().as_str() {
            "ICD10" => Some(Self::ICD10),
            "ICPC2" => Some(Self::ICPC2),
            "NKPK" => Some(Self::NKPK),
            "PHBU" => Some(Self::PHBU),
            "NORPAT" => Some(Self::NORPAT),
            "ANATOMISK" => Some(Self::ANATOMISK),
            "NLK" => Some(Self::NLK),
            "PROVEMATERIALE" => Some(Self::PROVEMATERIALE),
            "UNDERSOKELSESMETODE" => Some(Self::UNDERSOKELSESMETODE),
            "TEKSTLIGERESULTATVERDIER" => Some(Self::TEKSTLIGERESULTATVERDIER),
            _ => None,
        }
    }

    /// Get API path for this code system
    pub fn as_api_path(&self) -> &'static str {
        match self {
            Self::ICD10 => "ICD10",
            Self::ICPC2 => "ICPC2",
            Self::NKPK => "NKPK",
            Self::PHBU => "PHBU",
            Self::NORPAT => "NORPAT",
            Self::ANATOMISK => "ANATOMISK",
            Self::NLK => "NLK",
            Self::PROVEMATERIALE => "PROVEMATERIALE",
            Self::UNDERSOKELSESMETODE => "UNDERSOKELSESMETODE",
            Self::TEKSTLIGERESULTATVERDIER => "TEKSTLIGERESULTATVERDIER",
        }
    }

    /// Get all supported code systems
    pub fn all() -> Vec<Self> {
        vec![
            Self::ICD10,
            Self::ICPC2,
            Self::NKPK,
            Self::PHBU,
            Self::NORPAT,
            Self::ANATOMISK,
            Self::NLK,
            Self::PROVEMATERIALE,
            Self::UNDERSOKELSESMETODE,
            Self::TEKSTLIGERESULTATVERDIER,
        ]
    }
}

impl std::fmt::Display for CodeSystem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_api_path())
    }
}
