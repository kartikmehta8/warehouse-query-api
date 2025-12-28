//! Core data models for the Warehouse Query API.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// HTTP methods supported by the API.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum HttpMethod {
    GET,
    POST,
    PUT,
    DELETE,
    PATCH,
}

/// Authentication mechanisms.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AuthType {
    None,
    Bearer(String),
    ApiKey(String),
    Basic { username: String, password: String },
}

pub type QueryParams = HashMap<String, String>;
pub type Headers = HashMap<String, String>;
pub type BodyParams = serde_json::Value;

/// A complete warehouse API request.
#[derive(Debug, Clone, Serialize)]
pub struct WarehouseRequest {
    pub endpoint: String,
    pub method: HttpMethod,
    pub query_params: Option<QueryParams>,
    pub headers: Option<Headers>,
    pub body: Option<BodyParams>,
    pub auth: AuthType,
    pub timeout_seconds: Option<u64>,
    pub retry_count: Option<u32>,
    pub cache_results: bool,
}

/// Response from an API request.
#[derive(Debug, Serialize, Deserialize)]
pub struct WarehouseResponse {
    pub status: u16,
    pub data: serde_json::Value,
    pub cached: bool,
    pub execution_time_ms: u64,
}

/// Request payload for building a query.
#[derive(Debug, Deserialize)]
pub struct BuildQueryRequest {
    pub endpoint: String,
    pub method: Option<String>,
    pub query_params: Option<QueryParams>,
    pub headers: Option<Headers>,
    pub body: Option<BodyParams>,
    pub auth_token: Option<String>,
    pub timeout_seconds: Option<u64>,
    pub retry_count: Option<u32>,
    pub cache_results: Option<bool>,
}

/// Response containing the built query.
#[derive(Debug, Serialize)]
pub struct BuildQueryResponse {
    pub request: WarehouseRequest,
    pub message: String,
}
