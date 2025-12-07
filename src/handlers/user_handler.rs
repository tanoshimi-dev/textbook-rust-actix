use actix_web::{get, post, web, HttpResponse, Responder};
use sqlx::PgPool;
use uuid::Uuid;
use validator::Validate;
use bcrypt::{hash, verify, DEFAULT_COST};

use crate::models::{LoginUser, RegisterUser, User, UserResponse};
use crate::services::email_service::EmailService;

#[post("/auth/register")]
pub async fn register(
    pool: web::Data<PgPool>,
    email_service: web::Data<EmailService>,
    user: web::Json<RegisterUser>,
) -> impl Responder {
    if let Err(e) = user.validate() {
        return HttpResponse::BadRequest().json(serde_json::json!({
            "error": "Validation failed",
            "details": e.to_string()
        }));
    }

    let password_hash = match hash(&user.password, DEFAULT_COST) {
        Ok(hash) => hash,
        Err(e) => {
            log::error!("Failed to hash password: {}", e);
            return HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to process password"
            }));
        }
    };

    let result = sqlx::query_as::<_, User>(
        "INSERT INTO users (email, username, password_hash)
         VALUES ($1, $2, $3)
         RETURNING *",
    )
    .bind(&user.email)
    .bind(&user.username)
    .bind(&password_hash)
    .fetch_one(pool.get_ref())
    .await;

    match result {
        Ok(new_user) => {
            if let Err(e) = email_service.send_welcome_email(&new_user.email, &new_user.username).await {
                log::error!("Failed to send welcome email: {}", e);
            }

            let user_response: UserResponse = new_user.into();
            HttpResponse::Created().json(user_response)
        }
        Err(e) => {
            if e.to_string().contains("duplicate key") {
                HttpResponse::Conflict().json(serde_json::json!({
                    "error": "User with this email or username already exists"
                }))
            } else {
                log::error!("Failed to create user: {}", e);
                HttpResponse::InternalServerError().json(serde_json::json!({
                    "error": "Failed to create user"
                }))
            }
        }
    }
}

#[post("/auth/login")]
pub async fn login(pool: web::Data<PgPool>, credentials: web::Json<LoginUser>) -> impl Responder {
    if let Err(e) = credentials.validate() {
        return HttpResponse::BadRequest().json(serde_json::json!({
            "error": "Validation failed",
            "details": e.to_string()
        }));
    }

    let result = sqlx::query_as::<_, User>("SELECT * FROM users WHERE email = $1")
        .bind(&credentials.email)
        .fetch_optional(pool.get_ref())
        .await;

    match result {
        Ok(Some(user)) => {
            match verify(&credentials.password, &user.password_hash) {
                Ok(valid) => {
                    if valid {
                        let user_response: UserResponse = user.into();
                        HttpResponse::Ok().json(serde_json::json!({
                            "message": "Login successful",
                            "user": user_response
                        }))
                    } else {
                        HttpResponse::Unauthorized().json(serde_json::json!({
                            "error": "Invalid credentials"
                        }))
                    }
                }
                Err(e) => {
                    log::error!("Password verification error: {}", e);
                    HttpResponse::InternalServerError().json(serde_json::json!({
                        "error": "Authentication failed"
                    }))
                }
            }
        }
        Ok(None) => HttpResponse::Unauthorized().json(serde_json::json!({
            "error": "Invalid credentials"
        })),
        Err(e) => {
            log::error!("Database error: {}", e);
            HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Authentication failed"
            }))
        }
    }
}

#[get("/users/{id}")]
pub async fn get_user(pool: web::Data<PgPool>, id: web::Path<Uuid>) -> impl Responder {
    let result = sqlx::query_as::<_, User>("SELECT * FROM users WHERE id = $1")
        .bind(id.into_inner())
        .fetch_optional(pool.get_ref())
        .await;

    match result {
        Ok(Some(user)) => {
            let user_response: UserResponse = user.into();
            HttpResponse::Ok().json(user_response)
        }
        Ok(None) => HttpResponse::NotFound().json(serde_json::json!({
            "error": "User not found"
        })),
        Err(e) => {
            log::error!("Database error: {}", e);
            HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to fetch user"
            }))
        }
    }
}
