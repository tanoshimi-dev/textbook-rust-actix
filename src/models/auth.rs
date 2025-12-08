use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

// JWT Claims structure
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Claims {
    pub sub: String,      // Subject (user_id)
    pub email: String,    // User email
    pub username: String, // Username
    pub exp: i64,        // Expiry timestamp
    pub iat: i64,        // Issued at timestamp
    pub token_type: TokenType, // Access or Refresh
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum TokenType {
    Access,
    Refresh,
}

impl Claims {
    pub fn new(user_id: Uuid, email: String, username: String, token_type: TokenType, expires_in_minutes: i64) -> Self {
        let now = Utc::now();
        let exp = (now + Duration::minutes(expires_in_minutes)).timestamp();
        
        Claims {
            sub: user_id.to_string(),
            email,
            username,
            exp,
            iat: now.timestamp(),
            token_type,
        }
    }
}

// Session model for database-backed sessions
#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct Session {
    pub id: Uuid,
    pub user_id: Uuid,
    pub session_token: String,
    pub expires_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CreateSession {
    pub user_id: Uuid,
    pub session_token: String,
    pub expires_at: DateTime<Utc>,
}

// Authentication response with tokens
#[derive(Debug, Serialize)]
pub struct AuthResponse {
    pub user: crate::models::user::UserResponse,
    pub access_token: String,
    pub refresh_token: String,
    pub token_type: String,
    pub expires_in: i64,
}

// Session authentication response
#[derive(Debug, Serialize)]
pub struct SessionAuthResponse {
    pub user: crate::models::user::UserResponse,
    pub session_token: String,
    pub expires_at: DateTime<Utc>,
}

// Token refresh request
#[derive(Debug, Deserialize)]
pub struct RefreshTokenRequest {
    pub refresh_token: String,
}

// Token refresh response
#[derive(Debug, Serialize)]
pub struct RefreshTokenResponse {
    pub access_token: String,
    pub token_type: String,
    pub expires_in: i64,
}

