use actix_web::{cookie::Cookie, post, web, HttpResponse, Responder};
use bcrypt::verify;
use sqlx::PgPool;
use time::Duration;
use validator::Validate;

use crate::models::{
    AuthResponse, LoginUser, RefreshTokenRequest, RefreshTokenResponse, SessionAuthResponse,
    TokenType, User, UserResponse,
};
use crate::utils::{JwtUtils, SessionUtils};

/// Token-based login handler
/// POST /auth/token/login
#[post("/auth/token/login")]
pub async fn token_login(pool: web::Data<PgPool>, login_user: web::Json<LoginUser>) -> impl Responder {
    // Validate login credentials
    if let Err(_) = login_user.validate() {
        return HttpResponse::BadRequest().json(serde_json::json!({
            "error": "Invalid login credentials format"
        }));
    }

    // Query user from database by email
    let user_query = sqlx::query_as::<_, User>(
        "SELECT id, username, email, password_hash, created_at, updated_at FROM users WHERE email = $1"
    )
    .bind(&login_user.email)
    .fetch_optional(&**pool)
    .await;

    let user = match user_query {
        Ok(Some(u)) => u,
        Ok(None) => {
            return HttpResponse::Unauthorized().json(serde_json::json!({
                "error": "Invalid email or password"
            }))
        }
        Err(_) => {
            return HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Database error"
            }))
        }
    };

    // Verify password using bcrypt
    let password_valid = match verify(&login_user.password, &user.password_hash) {
        Ok(result) => result,
        Err(_) => {
            return HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Password verification error"
            }))
        }
    };

    if !password_valid {
        return HttpResponse::Unauthorized().json(serde_json::json!({
            "error": "Invalid email or password"
        }));
    }

    // Generate JWT tokens using JwtUtils static methods
    let access_token =
        match JwtUtils::create_access_token(user.id, user.email.clone(), user.username.clone()) {
            Ok(token) => token,
            Err(_) => {
                return HttpResponse::InternalServerError().json(serde_json::json!({
                    "error": "Failed to generate access token"
                }))
            }
        };

    let refresh_token_value =
        match JwtUtils::create_refresh_token(user.id, user.email.clone(), user.username.clone()) {
            Ok(token) => token,
            Err(_) => {
                return HttpResponse::InternalServerError().json(serde_json::json!({
                    "error": "Failed to generate refresh token"
                }))
            }
        };

    // Create UserResponse including created_at field
    let user_response = UserResponse {
        id: user.id,
        username: user.username,
        email: user.email,
        created_at: user.created_at,
    };

    let auth_response = AuthResponse {
        user: user_response,
        access_token,
        refresh_token: refresh_token_value,
        token_type: "Bearer".to_string(),
        expires_in: JwtUtils::get_access_token_expiry(),
    };

    HttpResponse::Ok().json(auth_response)
}

/// Token refresh handler
/// POST /auth/token/refresh
#[post("/auth/token/refresh")]
async fn refresh_token(refresh_request: web::Json<RefreshTokenRequest>) -> impl Responder {
    // Verify and extract claims from refresh token
    let claims = match JwtUtils::verify_token(&refresh_request.refresh_token) {
        Ok(c) => c,
        Err(_) => {
            return HttpResponse::Unauthorized().json(serde_json::json!({
                "error": "Invalid or expired refresh token"
            }))
        }
    };

    // Check token type is Refresh
    if claims.token_type != TokenType::Refresh {
        return HttpResponse::Unauthorized().json(serde_json::json!({
            "error": "Invalid token type"
        }));
    }

    // Parse UUID from claims.sub
    let user_id = match uuid::Uuid::parse_str(&claims.sub) {
        Ok(id) => id,
        Err(_) => {
            return HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Invalid user ID in token"
            }))
        }
    };

    // Generate new access token
    let access_token = match JwtUtils::create_access_token(user_id, claims.email, claims.username) {
        Ok(token) => token,
        Err(_) => {
            return HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to generate access token"
            }))
        }
    };

    let response = RefreshTokenResponse {
        access_token,
        token_type: "Bearer".to_string(),
        expires_in: JwtUtils::get_access_token_expiry(),
    };

    HttpResponse::Ok().json(response)
}

/// Session-based login handler
/// POST /auth/session/login
#[post("/auth/session/login")]
pub async fn session_login(
    pool: web::Data<PgPool>,
    login_user: web::Json<LoginUser>,
) -> impl Responder {
    // Validate login credentials
    if let Err(_) = login_user.validate() {
        return HttpResponse::BadRequest().json(serde_json::json!({
            "error": "Invalid login credentials format"
        }));
    }

    // Query user from database
    let user_query = sqlx::query_as::<_, User>(
        "SELECT id, username, email, password_hash, created_at, updated_at FROM users WHERE email = $1"
    )
    .bind(&login_user.email)
    .fetch_optional(&**pool)
    .await;

    let user = match user_query {
        Ok(Some(u)) => u,
        Ok(None) => {
            return HttpResponse::Unauthorized().json(serde_json::json!({
                "error": "Invalid email or password"
            }))
        }
        Err(_) => {
            return HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Database error"
            }))
        }
    };

    // Verify password using bcrypt
    let password_valid = match verify(&login_user.password, &user.password_hash) {
        Ok(result) => result,
        Err(_) => {
            return HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Password verification error"
            }))
        }
    };

    if !password_valid {
        return HttpResponse::Unauthorized().json(serde_json::json!({
            "error": "Invalid email or password"
        }));
    }

    // Create session using SessionUtils
    let session = match SessionUtils::create_session(&pool, user.id).await {
        Ok(s) => s,
        Err(_) => {
            return HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to create session"
            }))
        }
    };

    // Create HTTP-only cookie with 24-hour max age
    let cookie = Cookie::build("session_token", session.session_token.clone())
        .path("/")
        .http_only(true)
        .max_age(Duration::hours(24))
        .finish();

    // Create UserResponse including created_at field
    let user_response = UserResponse {
        id: user.id,
        username: user.username,
        email: user.email,
        created_at: user.created_at,
    };

    let session_response = SessionAuthResponse {
        user: user_response,
        session_token: session.session_token,
        expires_at: session.expires_at,
    };

    HttpResponse::Ok().cookie(cookie).json(session_response)
}

/// Token logout handler
/// POST /auth/token/logout
#[post("/auth/token/logout")]
pub async fn token_logout() -> impl Responder {
    // Token-based logout - return success message
    // In a production system, you could implement token blacklisting here
    HttpResponse::Ok().json(serde_json::json!({
        "message": "Successfully logged out"
    }))
}

/// Session logout handler
/// POST /auth/session/logout
#[post("/auth/session/logout")]
pub async fn session_logout(pool: web::Data<PgPool>, req: actix_web::HttpRequest) -> impl Responder {
    // Get session_token from cookie
    let session_token = match req.cookie("session_token") {
        Some(cookie) => cookie.value().to_string(),
        None => {
            return HttpResponse::Unauthorized().json(serde_json::json!({
                "error": "No session found"
            }))
        }
    };

    // Delete session using SessionUtils
    match SessionUtils::delete_session(&pool, &session_token).await {
        Ok(_) => {
            // Clear cookie by setting max_age to 0
            let cookie = Cookie::build("session_token", "")
                .path("/")
                .http_only(true)
                .max_age(Duration::seconds(0))
                .finish();

            HttpResponse::Ok().cookie(cookie).json(serde_json::json!({
                "message": "Successfully logged out"
            }))
        }
        Err(_) => HttpResponse::InternalServerError().json(serde_json::json!({
            "error": "Failed to logout"
        })),
    }
}

/// Get current user handler
/// POST /auth/me
#[post("/auth/me")]
pub async fn get_current_user(
    pool: web::Data<PgPool>,
    user: web::ReqData<crate::models::Claims>,
) -> impl Responder {
    // Parse UUID from claims.sub
    let user_id = match uuid::Uuid::parse_str(&user.sub) {
        Ok(id) => id,
        Err(_) => {
            return HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Invalid user ID in token"
            }))
        }
    };

    // Query user by id from database
    let user_query = sqlx::query_as::<_, User>(
        "SELECT id, username, email, password_hash, created_at, updated_at FROM users WHERE id = $1"
    )
    .bind(user_id)
    .fetch_optional(&**pool)
    .await;

    let user = match user_query {
        Ok(Some(u)) => u,
        Ok(None) => {
            return HttpResponse::NotFound().json(serde_json::json!({
                "error": "User not found"
            }))
        }
        Err(_) => {
            return HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Database error"
            }))
        }
    };

    // Return UserResponse with all fields including created_at
    let user_response = UserResponse {
        id: user.id,
        email: user.email,
        username: user.username,
        created_at: user.created_at,
    };

    HttpResponse::Ok().json(user_response)
}

/// Configure authentication routes
pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(token_login)
        .service(refresh_token)
        .service(session_login)
        .service(token_logout)
        .service(session_logout)
        .service(get_current_user);
}
