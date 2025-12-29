mod config;
mod handlers;
mod services;

use actix_web::{web, App, HttpServer};
use config::AppConfig;
use handlers::circulating_supply;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    env_logger::init_from_env(env_logger::Env::new().default_filter_or("info"));
    dotenvy::dotenv().ok();

    let config = AppConfig::from_env().expect("Failed to load configuration");
    let host = std::env::var("HOST").unwrap_or_else(|_| "127.0.0.1".to_string());
    let port = std::env::var("PORT")
        .unwrap_or_else(|_| "8080".to_string())
        .parse::<u16>()
        .expect("Invalid PORT");

    log::info!("Starting server at {}:{}", host, port);
    log::info!("RPC URL: {}", config.rpc_url);
    log::info!("Max Supply (Wei): {}", config.max_supply_wei);
    log::info!("Excluded Addresses: {:?}", config.excluded_addresses);

    let app_data = web::Data::new(config);

    HttpServer::new(move || {
        App::new()
            .app_data(app_data.clone())
            .route("/circulating-supply", web::get().to(circulating_supply))
            .route("/health", web::get().to(|| async { "OK" }))
    })
    .bind((host, port))?
    .run()
    .await
}
