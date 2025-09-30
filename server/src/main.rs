use axum::{
    routing::{get, post},
    http::StatusCode,
    Json, Router,
};
use serde::{Deserialize, Serialize}; 

// Define the structures to match the JSON data
#[derive(Deserialize, Serialize, Debug)]
struct ControllerData {
    controller_name: String,
    routing: RoutingConfig,
    netrabbit_config: NetRabbitConfig,
}

#[derive(Deserialize, Serialize, Debug)]
struct RoutingConfig {
    path: String,
    host: String,
    scope_options: Option<serde_json::Value>,
    version_options: Option<serde_json::Value>,
    routes: Vec<RouteInfo>,  // Add the routes array
}

#[derive(Deserialize, Serialize, Debug)]
struct RouteInfo {
    path: String,
    method: i32,  // Using i32 for the method enum
}

#[derive(Deserialize, Serialize, Debug)]
struct NetRabbitConfig {
    time: i32,
    request_amount: i32,
}

#[tokio::main]
async fn main() {
    // build our application with routes
    let app = Router::new()
        .route("/", get(root))
        .route("/api/route-data", post(handle_route_data)); 

    println!("Server starting on 0.0.0.0:3001");
    
    // run our app with hyper
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3001").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

// existing root handler
async fn root() -> &'static str {
    "Hello, World!"
}

// new handler for route data
async fn handle_route_data(
    Json(payload): Json<ControllerData>,
) -> (StatusCode, Json<serde_json::Value>) {
    println!("Received controller data:");
    println!("Controller name: {}", payload.controller_name);
    println!("Routing config: {:#?}", payload.routing);
    println!("Routes:");
    for route in &payload.routing.routes {
        println!("  Path: {}, Method: {}", route.path, route.method);
    }
    println!("netrabbit config: {:#?}", payload.netrabbit_config);

    (
        StatusCode::OK,
        Json(serde_json::json!({
            "status": "success",
            "message": format!("Route data received for {} with {} routes", 
                payload.controller_name, 
                payload.routing.routes.len()
            )
        }))
    )
}