mod db;
mod handlers;
mod middleware;
mod models;
mod services;
mod utils;

use actix_cors::Cors;
use actix_web::{middleware::Logger, web, App, HttpServer};
use dotenv::dotenv;
use std::env;

use handlers::*;
use middleware::{JwtAuth, RequestLogger};
use services::EmailService;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenv().ok();
    env_logger::init_from_env(env_logger::Env::new().default_filter_or("info"));

    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");

    let host = env::var("SERVER_HOST").unwrap_or_else(|_| "127.0.0.1".to_string());
    let port = env::var("SERVER_PORT")
        .unwrap_or_else(|_| "8080".to_string())
        .parse::<u16>()
        .expect("SERVER_PORT must be a valid number");

    log::info!("Connecting to database...");
    let pool = db::create_pool(&database_url)
        .await
        .expect("Failed to create database pool");

    log::info!("Running database migrations...");
    db::run_migrations(&pool)
        .await
        .expect("Failed to run migrations");

    let email_service = EmailService::new();

    log::info!("Starting server at http://{}:{}", host, port);

    HttpServer::new(move || {
        let cors = Cors::default()
            .allow_any_origin()
            .allow_any_method()
            .allow_any_header()
            .max_age(3600);

        App::new()
            .app_data(web::Data::new(pool.clone()))
            .app_data(web::Data::new(email_service.clone()))
            .wrap(cors)
            .wrap(Logger::default())
            .wrap(RequestLogger)
            .service(health_check)
            .service(
                web::scope("/api")
                    // Authentication endpoints (public)
                    .service(register)
                    .service(login)
                    .service(token_login)
                    .service(session_login)
                    .service(refresh_token)
                    .service(token_logout)
                    .service(session_logout)
                    // Protected authentication endpoints
                    .service(web::scope("").wrap(JwtAuth).service(get_current_user))
                    // Product endpoints (public for now)
                    .service(get_all_products)
                    .service(get_product_by_id)
                    .service(create_product)
                    .service(update_product)
                    .service(delete_product)
                    .service(get_products_by_category)
                    // User endpoints (public for now)
                    .service(get_user),
            )
    })
    .bind((host.as_str(), port))?
    .run()
    .await
}
