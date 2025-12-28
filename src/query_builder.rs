//! Type-safe builder pattern for constructing warehouse API requests.

use crate::models::*;
use std::marker::PhantomData;

pub trait EndpointState {}
pub struct NoEndpoint;
pub struct HasEndpoint;

impl EndpointState for NoEndpoint {}
impl EndpointState for HasEndpoint {}

/// Type-safe builder for constructing warehouse requests.
pub struct WarehouseQueryBuilder<E: EndpointState> {
    endpoint: Option<String>,
    method: HttpMethod,
    query_params: Option<QueryParams>,
    headers: Option<Headers>,
    body: Option<BodyParams>,
    auth: AuthType,
    timeout_seconds: Option<u64>,
    retry_count: Option<u32>,
    cache_results: bool,
    _endpoint_state: PhantomData<E>,
}

impl WarehouseQueryBuilder<NoEndpoint> {
    /// Creates a new builder.
    pub fn new() -> Self {
        Self {
            endpoint: None,
            method: HttpMethod::GET,
            query_params: None,
            headers: None,
            body: None,
            auth: AuthType::None,
            timeout_seconds: None,
            retry_count: None,
            cache_results: false,
            _endpoint_state: PhantomData,
        }
    }

    /// Sets the API endpoint (required).
    pub fn endpoint(self, endpoint: impl Into<String>) -> WarehouseQueryBuilder<HasEndpoint> {
        WarehouseQueryBuilder {
            endpoint: Some(endpoint.into()),
            method: self.method,
            query_params: self.query_params,
            headers: self.headers,
            body: self.body,
            auth: self.auth,
            timeout_seconds: self.timeout_seconds,
            retry_count: self.retry_count,
            cache_results: self.cache_results,
            _endpoint_state: PhantomData,
        }
    }
}

impl WarehouseQueryBuilder<HasEndpoint> {
    /// Sets the HTTP method.
    pub fn method(mut self, method: HttpMethod) -> Self {
        self.method = method;
        self
    }

    /// Sets query parameters.
    pub fn query_params(mut self, params: QueryParams) -> Self {
        self.query_params = Some(params);
        self
    }

    /// Adds a single query parameter.
    #[allow(dead_code)]
    pub fn query_param(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        let mut params = self.query_params.unwrap_or_default();
        params.insert(key.into(), value.into());
        self.query_params = Some(params);
        self
    }

    /// Sets HTTP headers.
    pub fn headers(mut self, headers: Headers) -> Self {
        self.headers = Some(headers);
        self
    }

    /// Adds a single HTTP header.
    #[allow(dead_code)]
    pub fn header(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        let mut headers = self.headers.unwrap_or_default();
        headers.insert(key.into(), value.into());
        self.headers = Some(headers);
        self
    }

    /// Sets the request body.
    pub fn body(mut self, body: BodyParams) -> Self {
        self.body = Some(body);
        self
    }

    /// Sets the body from a JSON string.
    #[allow(dead_code)]
    pub fn body_json(mut self, json: &str) -> Result<Self, serde_json::Error> {
        let value = serde_json::from_str(json)?;
        self.body = Some(value);
        Ok(self)
    }

    /// Sets bearer token authentication.
    pub fn bearer_auth(mut self, token: impl Into<String>) -> Self {
        self.auth = AuthType::Bearer(token.into());
        self
    }

    /// Sets API key authentication.
    #[allow(dead_code)]
    pub fn api_key_auth(mut self, key: impl Into<String>) -> Self {
        self.auth = AuthType::ApiKey(key.into());
        self
    }

    /// Sets HTTP Basic authentication.
    #[allow(dead_code)]
    pub fn basic_auth(mut self, username: impl Into<String>, password: impl Into<String>) -> Self {
        self.auth = AuthType::Basic {
            username: username.into(),
            password: password.into(),
        };
        self
    }

    /// Sets the timeout in seconds.
    pub fn timeout(mut self, seconds: u64) -> Self {
        self.timeout_seconds = Some(seconds);
        self
    }

    /// Sets retry attempts on failure.
    pub fn retry(mut self, count: u32) -> Self {
        self.retry_count = Some(count);
        self
    }

    /// Enables/disables result caching.
    pub fn cache(mut self, enabled: bool) -> Self {
        self.cache_results = enabled;
        self
    }

    /// Builds the warehouse request.
    pub fn build(self) -> Result<WarehouseRequest, BuildError> {
        if let Some(ref endpoint) = self.endpoint {
            if endpoint.is_empty() {
                return Err(BuildError::EmptyEndpoint);
            }
        }

        match self.method {
            HttpMethod::POST | HttpMethod::PUT | HttpMethod::PATCH => {
                if self.body.is_none() {
                    return Err(BuildError::MissingBody);
                }
            }
            _ => {}
        }

        Ok(WarehouseRequest {
            endpoint: self.endpoint.unwrap(),
            method: self.method,
            query_params: self.query_params,
            headers: self.headers,
            body: self.body,
            auth: self.auth,
            timeout_seconds: self.timeout_seconds,
            retry_count: self.retry_count,
            cache_results: self.cache_results,
        })
    }
}

/// Build errors.
#[derive(Debug, thiserror::Error)]
pub enum BuildError {
    #[error("Endpoint cannot be empty")]
    EmptyEndpoint,
    #[error("Body is required for POST/PUT/PATCH requests")]
    MissingBody,
    #[error("Invalid JSON body: {0}")]
    InvalidJson(#[from] serde_json::Error),
}

impl WarehouseQueryBuilder<NoEndpoint> {
    /// Preset builder for fetching reports.
    pub fn fetch_reports() -> WarehouseQueryBuilder<HasEndpoint> {
        WarehouseQueryBuilder::new()
            .endpoint("reports")
            .method(HttpMethod::GET)
            .cache(true)
    }

    /// Preset builder for creating a new report.
    pub fn create_report() -> WarehouseQueryBuilder<HasEndpoint> {
        WarehouseQueryBuilder::new()
            .endpoint("reports")
            .method(HttpMethod::POST)
            .header("Content-Type", "application/json")
    }

    /// Preset builder for running analytics queries.
    pub fn analytics_query() -> WarehouseQueryBuilder<HasEndpoint> {
        WarehouseQueryBuilder::new()
            .endpoint("analytics/query")
            .method(HttpMethod::POST)
            .timeout(300)
            .retry(3)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_builder() {
        let request = WarehouseQueryBuilder::new()
            .endpoint("reports")
            .method(HttpMethod::GET)
            .build()
            .unwrap();

        assert_eq!(request.endpoint, "reports");
    }

    #[test]
    fn test_builder_with_all_options() {
        let mut query_params = QueryParams::new();
        query_params.insert("limit".to_string(), "10".to_string());

        let request = WarehouseQueryBuilder::new()
            .endpoint("users")
            .method(HttpMethod::GET)
            .query_params(query_params)
            .bearer_auth("secret-token")
            .timeout(30)
            .retry(3)
            .cache(true)
            .build()
            .unwrap();

        assert_eq!(request.endpoint, "users");
        assert!(request.cache_results);
    }

    #[test]
    fn test_fluent_api() {
        let request = WarehouseQueryBuilder::new()
            .endpoint("reports")
            .query_param("year", "2024")
            .query_param("month", "01")
            .header("X-Request-ID", "12345")
            .header("X-Client-Version", "1.0")
            .build()
            .unwrap();

        assert!(request.query_params.is_some());
        assert!(request.headers.is_some());
    }

    #[test]
    fn test_preset_builders() {
        let request = WarehouseQueryBuilder::fetch_reports()
            .query_param("limit", "10")
            .build()
            .unwrap();

        assert_eq!(request.endpoint, "reports");
        assert!(request.cache_results);
    }
}
