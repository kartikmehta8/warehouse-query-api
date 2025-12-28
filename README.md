# Warehouse Query API - Builder Pattern Demo

![banner](./banner.png)

A REST API demonstrating the Builder Pattern in Rust with type-state pattern for compile-time safety.

## The Problem This Solves

**Before (Without Builder):**
```rust
// Parameter hell - which is which??
let request = WarehouseRequest::new(
    "reports",
    HttpMethod::GET,
    Some(query_params),
    None,  // headers?
    None,  // body?
    AuthType::Bearer("token".into()),
    Some(30),  // timeout?
    Some(3),   // retry?
    true,      // cache?
);
```

**After (With Builder):**
```rust
// ✅ Crystal clear, fluent API.
let request = WarehouseQueryBuilder::new()
    .endpoint("reports")
    .query_param("limit", "10")
    .bearer_auth("token")
    .timeout(30)
    .retry(3)
    .cache(true)
    .build()?;
```

## Features

1. **Fluent API**: Method chaining for readability.
2. **Type-State Pattern**: Compile-time enforcement of required fields.
3. **Optional Parameters**: Only set what you need.
4. **Validation**: Built-in validation before building.
5. **Preset Builders**: Common patterns pre-configured.

## Running the Project
```bash
cargo run
```

Server starts on `http://localhost:3000`

## API Examples

### Build a Query
```bash
curl -X POST http://localhost:3000/query/build \
  -H "Content-Type: application/json" \
  -d '{
    "endpoint": "reports",
    "method": "GET",
    "query_params": {
      "limit": "10",
      "offset": "0"
    },
    "cache_results": true
  }'
```

### Execute a Query
```bash
curl -X POST http://localhost:3000/query/execute \
  -H "Content-Type: application/json" \
  -d '{
    "endpoint": "analytics/query",
    "method": "POST",
    "body": {
      "query": "SELECT * FROM sales WHERE year = 2024"
    },
    "auth_token": "demo-token",
    "timeout_seconds": 300,
    "retry_count": 3
  }'
```

### Get Examples
```bash
curl http://localhost:3000/query/examples
```

## Builder Pattern Benefits

- **Readable**: Clear, self-documenting code.
- **Flexible**: Add parameters in any order.
- **Type-Safe**: Compiler catches missing required fields.
- **Maintainable**: Easy to add new optional parameters.
- **Testable**: Clean, focused unit tests.

## Type-State Pattern

The builder uses Rust's type system to enforce rules:
```rust
// ❌ Won't compile - missing endpoint!
let request = WarehouseQueryBuilder::new()
    .method(HttpMethod::GET)
    .build();  // ERROR: build() not available!

// ✅ Compiles - endpoint is set.
let request = WarehouseQueryBuilder::new()
    .endpoint("reports")
    .build()?;  // OK!
```
