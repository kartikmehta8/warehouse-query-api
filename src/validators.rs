//! Request validation for warehouse API requests.

use crate::models::*;

/// Validates a request before execution.
pub fn validate_request(request: &WarehouseRequest) -> Result<(), String> {
    if request.endpoint.is_empty() {
        return Err("Endpoint cannot be empty".to_string());
    }

    if !request.endpoint.chars().all(|c| c.is_alphanumeric() || c == '/' || c == '-' || c == '_') {
        return Err("Endpoint contains invalid characters".to_string());
    }

    if let Some(timeout) = request.timeout_seconds {
        if timeout == 0 {
            return Err("Timeout must be greater than 0".to_string());
        }
        if timeout > 3600 {
            return Err("Timeout cannot exceed 1 hour (3600 seconds)".to_string());
        }
    }

    if let Some(retry) = request.retry_count {
        if retry > 10 {
            return Err("Retry count cannot exceed 10".to_string());
        }
    }

    match request.method {
        HttpMethod::POST | HttpMethod::PUT | HttpMethod::PATCH => {
            if request.body.is_none() {
                return Err(format!("{:?} request requires a body", request.method));
            }
        }
        _ => {}
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::query_builder::WarehouseQueryBuilder;

    #[test]
    fn test_valid_request() {
        let request = WarehouseQueryBuilder::new()
            .endpoint("reports")
            .build()
            .unwrap();

        assert!(validate_request(&request).is_ok());
    }

    #[test]
    fn test_invalid_timeout() {
        let request = WarehouseQueryBuilder::new()
            .endpoint("reports")
            .timeout(0)
            .build()
            .unwrap();

        assert!(validate_request(&request).is_err());
    }
}
