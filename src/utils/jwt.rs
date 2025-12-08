use crate::models::{Claims, TokenType};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use std::env;

const ACCESS_TOKEN_EXPIRY: i64 = 15; // 15 minutes
const REFRESH_TOKEN_EXPIRY: i64 = 10080; // 7 days in minutes

pub struct JwtUtils;

impl JwtUtils {
    fn get_secret() -> String {
        env::var("JWT_SECRET").unwrap_or_else(|_| {
            "your-secret-key-change-this-in-production".to_string()
        })
    }

    pub fn generate_access_token(claims: Claims) -> Result<String, jsonwebtoken::errors::Error> {
        let secret = Self::get_secret();
        encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(secret.as_bytes()),
        )
    }

    pub fn generate_refresh_token(claims: Claims) -> Result<String, jsonwebtoken::errors::Error> {
        let secret = Self::get_secret();
        encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(secret.as_bytes()),
        )
    }

    pub fn verify_token(token: &str) -> Result<Claims, jsonwebtoken::errors::Error> {
        let secret = Self::get_secret();
        let token_data = decode::<Claims>(
            token,
            &DecodingKey::from_secret(secret.as_bytes()),
            &Validation::default(),
        )?;
        Ok(token_data.claims)
    }

    pub fn create_access_token(
        user_id: uuid::Uuid,
        email: String,
        username: String,
    ) -> Result<String, jsonwebtoken::errors::Error> {
        let claims = Claims::new(
            user_id,
            email,
            username,
            TokenType::Access,
            ACCESS_TOKEN_EXPIRY,
        );
        Self::generate_access_token(claims)
    }

    pub fn create_refresh_token(
        user_id: uuid::Uuid,
        email: String,
        username: String,
    ) -> Result<String, jsonwebtoken::errors::Error> {
        let claims = Claims::new(
            user_id,
            email,
            username,
            TokenType::Refresh,
            REFRESH_TOKEN_EXPIRY,
        );
        Self::generate_refresh_token(claims)
    }

    pub fn get_access_token_expiry() -> i64 {
        ACCESS_TOKEN_EXPIRY * 60 // Convert to seconds
    }
}
