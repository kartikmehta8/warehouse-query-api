//! HTTP request handlers for the warehouse query API.

use axum::{http::StatusCode, Json};
use crate::models::*;
use crate::query_builder::WarehouseQueryBuilder;
use crate::warehouse_client::WarehouseClient;
use crate::validators;

/// Builds a warehouse query from JSON request payload.
pub async fn build_query(
    Json(payload): Json<BuildQueryRequest>,
) -> Result<Json<BuildQueryResponse>, StatusCode> {
    let mut builder = WarehouseQueryBuilder::new()
        .endpoint(payload.endpoint);

    if let Some(method_str) = payload.method {
        let method = match method_str.to_uppercase().as_str() {
            "GET" => HttpMethod::GET,
            "POST" => HttpMethod::POST,
            "PUT" => HttpMethod::PUT,
            "DELETE" => HttpMethod::DELETE,
            "PATCH" => HttpMethod::PATCH,
            _ => return Err(StatusCode::BAD_REQUEST),
        };
        builder = builder.method(method);
    }

    if let Some(params) = payload.query_params {
        builder = builder.query_params(params);
    }

    if let Some(headers) = payload.headers {
        builder = builder.headers(headers);
    }

    if let Some(body) = payload.body {
        builder = builder.body(body);
    }

    if let Some(token) = payload.auth_token {
        builder = builder.bearer_auth(token);
    }

    if let Some(timeout) = payload.timeout_seconds {
        builder = builder.timeout(timeout);
    }

    if let Some(retry) = payload.retry_count {
        builder = builder.retry(retry);
    }

    if let Some(cache) = payload.cache_results {
        builder = builder.cache(cache);
    }

    let request = builder.build().map_err(|_| StatusCode::BAD_REQUEST)?;
    validators::validate_request(&request).map_err(|_| StatusCode::BAD_REQUEST)?;

    Ok(Json(BuildQueryResponse {
        request,
        message: "Query built successfully using builder pattern".to_string(),
    }))
}

/// Returns example queries for reference and testing.
pub async fn get_examples() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "examples": [
            {
                "name": "Fetch Reports",
                "description": "Get all reports with pagination",
                "request": {
                    "endpoint": "reports",
                    "method": "GET",
                    "query_params": {
                        "limit": "10",
                        "offset": "0"
                    },
                    "cache_results": true
                }
            },
            {
                "name": "Create Report",
                "description": "Create a new report",
                "request": {
                    "endpoint": "reports",
                    "method": "POST",
                    "body": {
                        "name": "Q1 Sales Report",
                        "data": {"revenue": 100000}
                    },
                    "auth_token": "your-token-here"
                }
            },
            {
                "name": "Analytics Query",
                "description": "Run a complex analytics query",
                "request": {
                    "endpoint": "analytics/query",
                    "method": "POST",
                    "body": {
                        "query": "SELECT * FROM sales WHERE year = 2024"
                    },
                    "timeout_seconds": 300,
                    "retry_count": 3
                }
            }
        ]
    }))
}

/// Builds and executes a warehouse query in one operation.
pub async fn execute_query(
    Json(payload): Json<BuildQueryRequest>,
) -> Result<Json<WarehouseResponse>, StatusCode> {
    let builder_result = build_query(Json(payload)).await?;
    let request = builder_result.0.request;

    let client = WarehouseClient::new("https://api.warehouse.example.com");
    let response = client.execute(request).await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(response))
}

/// Health check endpoint.
pub async fn health_check() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "status": "healthy",
        "service": "Warehouse Query API",
        "builder_pattern": "active"
    }))
}
