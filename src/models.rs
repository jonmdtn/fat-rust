use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ApiResponse {
    pub data: Vec<IcdCode>,
    pub total_pages: u32,
    pub total_records: u32,
    pub page_number: u32,
    pub page_size: u32,
    pub succeeded: bool,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct IcdCode {
    // Required fields (present in 100% of records)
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

    // Optional fields (based on analysis of 22,413 records)
    pub additional_atc_code_recommended: Option<bool>,  // 0.62%
    pub additional_code: Option<bool>,                    // 31.75%
    pub code_tip: Option<String>,                         // 1.02%
    pub definition: Option<String>,                       // 1.20%
    pub exclusion: Option<String>,                        // 9.16%
    pub gender_specific_code: Option<String>,             // 4.05%
    pub inclusion: Option<String>,                        // 17.70%
    pub non_specific_code: Option<String>,                // 11.52%
    pub notes: Option<String>,                            // 1.67%
    pub reportable_npr_status: Option<ReportableNprStatus>, // 98.51%
    pub star_code: Option<bool>,                          // 4.21%
    pub swordcodes: Option<String>,                       // 1.73%
    pub text_max60: Option<String>,                       // 88.37%
    pub valid_to: Option<String>,                         // 3.94%
}

#[derive(Debug, Deserialize, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ReportableNprStatus {
    pub active: bool,
    pub valid_from: String,
    pub status_change_date: String,
    pub valid_to: Option<String>,
}
