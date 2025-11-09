use poem_openapi::Object;
use serde::{Deserialize, Serialize};

#[derive(Debug, Object, Deserialize, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
#[oai(rename_all = "camelCase")]
pub struct ApiResponse {
    /// Array of ICD-10 code records
    pub data: Vec<IcdCode>,
    /// Total number of pages available
    pub total_pages: u32,
    /// Total number of records in the dataset
    pub total_records: u32,
    /// Current page number
    pub page_number: u32,
    /// Number of records per page
    pub page_size: u32,
    /// Whether the request succeeded
    pub succeeded: bool,
}

#[derive(Debug, Object, Deserialize, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
#[oai(rename_all = "camelCase")]
pub struct IcdCode {
    // Required fields (present in 100% of records)
    /// The ICD-10 code value
    pub code_value: String,
    /// Norwegian name/description of the code
    pub name_norwegian: String,
    /// Whether this code is currently active
    pub active: bool,
    /// Date when the status was last changed
    pub status_change_date: String,
    /// Hierarchy level in the ICD-10 tree (-1 for root)
    pub hierarchy_level: i32,
    /// Full path from root to this code
    pub path: Vec<String>,
    /// Whether this is a leaf node (no children)
    pub is_leaf_node: bool,
    /// Whether this code is reportable to NPR
    pub reportable_npr: bool,
    /// Compact version of the code (no dots/dashes)
    pub compact_code: String,
    /// Code of the parent node
    pub parent_code: String,
    /// Date from which this code is valid
    pub valid_from: String,

    // Optional fields (based on analysis of 22,413 records)
    /// Recommendation for additional ATC code (0.62%)
    #[oai(skip_serializing_if_is_none)]
    pub additional_atc_code_recommended: Option<bool>,
    /// Whether an additional code is needed (31.75%)
    #[oai(skip_serializing_if_is_none)]
    pub additional_code: Option<bool>,
    /// Tip/hint about using this code (1.02%)
    #[oai(skip_serializing_if_is_none)]
    pub code_tip: Option<String>,
    /// Definition of the code (1.20%)
    #[oai(skip_serializing_if_is_none)]
    pub definition: Option<String>,
    /// Exclusion criteria (9.16%)
    #[oai(skip_serializing_if_is_none)]
    pub exclusion: Option<String>,
    /// Gender-specific code indicator (4.05%)
    #[oai(skip_serializing_if_is_none)]
    pub gender_specific_code: Option<String>,
    /// Inclusion criteria (17.70%)
    #[oai(skip_serializing_if_is_none)]
    pub inclusion: Option<String>,
    /// Whether this is a non-specific code (11.52%)
    #[oai(skip_serializing_if_is_none)]
    pub non_specific_code: Option<String>,
    /// Additional notes (1.67%)
    #[oai(skip_serializing_if_is_none)]
    pub notes: Option<String>,
    /// Reportable NPR status details (98.51%)
    #[oai(skip_serializing_if_is_none)]
    pub reportable_npr_status: Option<ReportableNprStatus>,
    /// Whether this is a star code (4.21%)
    #[oai(skip_serializing_if_is_none)]
    pub star_code: Option<bool>,
    /// Sword codes reference (1.73%)
    #[oai(skip_serializing_if_is_none)]
    pub swordcodes: Option<String>,
    /// Shortened text (max 60 chars) (88.37%)
    #[oai(skip_serializing_if_is_none)]
    pub text_max60: Option<String>,
    /// Date until which this code is valid (3.94%)
    #[oai(skip_serializing_if_is_none)]
    pub valid_to: Option<String>,
}

#[derive(Debug, Object, Deserialize, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
#[oai(rename_all = "camelCase")]
pub struct ReportableNprStatus {
    /// Whether this status is active
    pub active: bool,
    /// Date from which this status is valid
    pub valid_from: String,
    /// Date when this status was changed
    pub status_change_date: String,
    /// Date until which this status is valid (optional)
    #[oai(skip_serializing_if_is_none)]
    pub valid_to: Option<String>,
}
