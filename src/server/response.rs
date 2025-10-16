use crate::database::AsnRecord;
use serde::{Deserialize, Serialize};

/// Response format for IP lookup
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LookupResponse {
    pub ip: String,
    pub announced: bool,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_ip: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_ip: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub as_number: Option<u32>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub as_country_code: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub as_description: Option<String>,
}

impl LookupResponse {
    /// Create a response for a found record
    pub fn found(ip: String, record: &AsnRecord) -> Self {
        Self {
            ip,
            announced: true,
            first_ip: Some(record.first_ip.to_string()),
            last_ip: Some(record.last_ip.to_string()),
            as_number: Some(record.number),
            as_country_code: Some(record.country.to_string()),
            as_description: Some(record.description.to_string()),
        }
    }

    /// Create a response for a not-found IP
    pub fn not_found(ip: String) -> Self {
        Self {
            ip,
            announced: false,
            first_ip: None,
            last_ip: None,
            as_number: None,
            as_country_code: None,
            as_description: None,
        }
    }
}
