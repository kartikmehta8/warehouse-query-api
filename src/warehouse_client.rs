//! Warehouse API client for executing requests.

use crate::models::*;
use crate::query_builder::WarehouseQueryBuilder;

/// Client for executing warehouse API requests.
pub struct WarehouseClient {
    base_url: String,
}

impl WarehouseClient {
    /// Creates a new client with the specified base URL.
    pub fn new(base_url: impl Into<String>) -> Self {
        Self {
            base_url: base_url.into(),
        }
    }

    /// Executes a request and returns the response.
    pub async fn execute(&self, request: WarehouseRequest) -> Result<WarehouseResponse, String> {
        println!("📊 Executing warehouse request:");
        println!("   URL: {}/{}", self.base_url, request.endpoint);
        println!("   Method: {:?}", request.method);
        
        if let Some(ref params) = request.query_params {
            println!("   Query Params: {:?}", params);
        }
        
        if let Some(ref headers) = request.headers {
            println!("   Headers: {:?}", headers);
        }
        
        if let Some(ref body) = request.body {
            println!("   Body: {}", serde_json::to_string_pretty(body).unwrap());
        }

        let response_data = serde_json::json!({
            "success": true,
            "data": {
                "reports": [
                    {"id": 1, "name": "Sales Report Q1"},
                    {"id": 2, "name": "Sales Report Q2"}
                ],
                "total": 2
            },
            "timestamp": "2024-01-15T10:30:00Z"
        });

        Ok(WarehouseResponse {
            status: 200,
            data: response_data,
            cached: request.cache_results,
            execution_time_ms: 150,
        })
    }

    /// Fetches reports with pagination.
    #[allow(dead_code)]
    pub async fn fetch_reports(&self, limit: u32, offset: u32) -> Result<WarehouseResponse, String> {
        let request = WarehouseQueryBuilder::fetch_reports()
            .query_param("limit", limit.to_string())
            .query_param("offset", offset.to_string())
            .bearer_auth("demo-token")
            .build()
            .map_err(|e| e.to_string())?;

        self.execute(request).await
    }

    /// Creates a new report.
    #[allow(dead_code)]
    pub async fn create_report(&self, name: &str, data: serde_json::Value) -> Result<WarehouseResponse, String> {
        let body = serde_json::json!({
            "name": name,
            "data": data,
            "created_at": chrono::Utc::now()
        });

        let request = WarehouseQueryBuilder::create_report()
            .body(body)
            .bearer_auth("demo-token")
            .retry(3)
            .build()
            .map_err(|e| e.to_string())?;

        self.execute(request).await
    }

    /// Runs an analytics query.
    #[allow(dead_code)]
    pub async fn run_analytics(&self, query: &str) -> Result<WarehouseResponse, String> {
        let body = serde_json::json!({
            "query": query,
            "format": "json"
        });

        let request = WarehouseQueryBuilder::analytics_query()
            .body(body)
            .bearer_auth("demo-token")
            .build()
            .map_err(|e| e.to_string())?;

        self.execute(request).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_fetch_reports() {
        let client = WarehouseClient::new("https://api.warehouse.example.com");
        let result = client.fetch_reports(10, 0).await;
        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn test_create_report() {
        let client = WarehouseClient::new("https://api.warehouse.example.com");
        let data = serde_json::json!({"revenue": 10000});
        let result = client.create_report("Q1 Sales", data).await;
        assert!(result.is_ok());
    }
}
