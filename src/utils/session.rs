use crate::models::Session;
use chrono::{Duration, Utc};
use rand::Rng;
use sqlx::PgPool;
use uuid::Uuid;

const SESSION_EXPIRY_HOURS: i64 = 24; // 24 hours

pub struct SessionUtils;

impl SessionUtils {
    pub fn generate_session_token() -> String {
        let random_bytes: [u8; 32] = rand::thread_rng().gen();
        hex::encode(random_bytes)
    }

    pub async fn create_session(
        pool: &PgPool,
        user_id: Uuid,
    ) -> Result<Session, sqlx::Error> {
        let session_token = Self::generate_session_token();
        let expires_at = Utc::now() + Duration::hours(SESSION_EXPIRY_HOURS);

        let session = sqlx::query_as::<_, Session>(
            r#"
            INSERT INTO sessions (user_id, session_token, expires_at)
            VALUES ($1, $2, $3)
            RETURNING id, user_id, session_token, expires_at, created_at, updated_at
            "#,
        )
        .bind(user_id)
        .bind(&session_token)
        .bind(expires_at)
        .fetch_one(pool)
        .await?;

        Ok(session)
    }

    pub async fn validate_session(
        pool: &PgPool,
        session_token: &str,
    ) -> Result<Option<Session>, sqlx::Error> {
        let session = sqlx::query_as::<_, Session>(
            r#"
            SELECT id, user_id, session_token, expires_at, created_at, updated_at
            FROM sessions
            WHERE session_token = $1 AND expires_at > NOW()
            "#,
        )
        .bind(session_token)
        .fetch_optional(pool)
        .await?;

        Ok(session)
    }

    pub async fn delete_session(
        pool: &PgPool,
        session_token: &str,
    ) -> Result<bool, sqlx::Error> {
        let result = sqlx::query(
            r#"
            DELETE FROM sessions
            WHERE session_token = $1
            "#,
        )
        .bind(session_token)
        .execute(pool)
        .await?;

        Ok(result.rows_affected() > 0)
    }

    pub async fn delete_user_sessions(
        pool: &PgPool,
        user_id: Uuid,
    ) -> Result<u64, sqlx::Error> {
        let result = sqlx::query(
            r#"
            DELETE FROM sessions
            WHERE user_id = $1
            "#,
        )
        .bind(user_id)
        .execute(pool)
        .await?;

        Ok(result.rows_affected())
    }

    pub async fn cleanup_expired_sessions(pool: &PgPool) -> Result<u64, sqlx::Error> {
        let result = sqlx::query(
            r#"
            DELETE FROM sessions
            WHERE expires_at < NOW()
            "#,
        )
        .execute(pool)
        .await?;

        Ok(result.rows_affected())
    }
}
