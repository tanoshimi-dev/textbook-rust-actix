# Authentication Implementation Summary

Complete documentation of the Actix-web authentication system with JWT and session-based authentication.

## Table of Contents

- [Overview](#overview)
- [Database Schema](#database-schema)
- [Models](#models)
- [Utilities](#utilities)
- [Middleware](#middleware)
- [Authentication Endpoints](#authentication-endpoints)
- [Configuration](#configuration)
- [Usage Examples](#usage-examples)
- [Security Features](#security-features)
- [Production Recommendations](#production-recommendations)
- [Architecture Decisions](#architecture-decisions)
- [File Structure](#file-structure)
- [Troubleshooting](#troubleshooting)

---

## Overview

This authentication system provides **two parallel authentication methods**:

1. **JWT Token-Based Authentication** - Stateless, REST API friendly
2. **Session-Based Authentication** - Database-backed, traditional web app friendly

Both methods use bcrypt password hashing and can be used independently or together. The system is designed to be production-ready with proper error handling, validation, and security measures.

### Key Features

- Dual authentication methods (JWT + Sessions)
- Password hashing with bcrypt
- Access and refresh token pattern
- HTTP-only secure cookies for sessions
- User input validation
- Database-backed session management
- Middleware for automatic authentication
- User information extraction from tokens

### Token Expiry Times

| Token Type | Expiry | Use Case |
|-----------|--------|----------|
| Access Token (JWT) | 15 minutes | API requests, short-lived |
| Refresh Token (JWT) | 7 days | Token renewal, longer-lived |
| Session Token (Database) | 24 hours | Session persistence |

---

## Database Schema

### Users Table

```sql
CREATE TABLE IF NOT EXISTS users (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    email VARCHAR(255) UNIQUE NOT NULL,
    username VARCHAR(50) UNIQUE NOT NULL,
    password_hash VARCHAR(255) NOT NULL,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX IF NOT EXISTS idx_users_email ON users(email);
```

**Columns:**
- `id` - UUID primary key, auto-generated
- `email` - User email, unique constraint for login lookup
- `username` - Display name, unique constraint
- `password_hash` - Bcrypt hashed password (never stored plaintext)
- `created_at` - Account creation timestamp
- `updated_at` - Last update timestamp

### Sessions Table

```sql
CREATE TABLE IF NOT EXISTS sessions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    session_token VARCHAR(255) UNIQUE NOT NULL,
    expires_at TIMESTAMP WITH TIME ZONE NOT NULL,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX IF NOT EXISTS idx_sessions_token ON sessions(session_token);
CREATE INDEX IF NOT EXISTS idx_sessions_user_id ON sessions(user_id);
CREATE INDEX IF NOT EXISTS idx_sessions_expires_at ON sessions(expires_at);
```

**Columns:**
- `id` - UUID primary key
- `user_id` - Foreign key to users, cascade delete
- `session_token` - Random 64-character hex token
- `expires_at` - Session expiration timestamp
- `created_at` - Session creation time
- `updated_at` - Last activity update

**Indexes:**
- `idx_sessions_token` - Fast session lookup by token
- `idx_sessions_user_id` - Find all sessions for a user
- `idx_sessions_expires_at` - Cleanup of expired sessions

---

## Models

### Claims

JWT claims structure for token payload:

```rust
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Claims {
    pub sub: String,           // Subject (user_id)
    pub email: String,         // User email
    pub username: String,      // Username
    pub exp: i64,             // Expiry timestamp (Unix epoch)
    pub iat: i64,             // Issued at timestamp (Unix epoch)
    pub token_type: TokenType, // Access or Refresh
}

impl Claims {
    pub fn new(
        user_id: Uuid, 
        email: String, 
        username: String, 
        token_type: TokenType, 
        expires_in_minutes: i64
    ) -> Self {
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
```

**Fields:**
- `sub` - Subject claim, contains the UUID as string
- `email` - User's email address
- `username` - User's display name
- `exp` - Expiration time as Unix timestamp
- `iat` - Issued at time as Unix timestamp
- `token_type` - Either `Access` or `Refresh` enum variant

### TokenType Enum

```rust
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum TokenType {
    Access,  // Short-lived token for API requests
    Refresh, // Long-lived token for refreshing access tokens
}
```

Serializes to JSON as `"access"` or `"refresh"`.

### Session

Database-backed session representation:

```rust
#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct Session {
    pub id: Uuid,
    pub user_id: Uuid,
    pub session_token: String,      // 64-char hex random token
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
```

### AuthResponse

Response after successful token-based login:

```rust
#[derive(Debug, Serialize)]
pub struct AuthResponse {
    pub user: UserResponse,
    pub access_token: String,        // Bearer token
    pub refresh_token: String,       // Refresh token
    pub token_type: String,          // "Bearer"
    pub expires_in: i64,             // Seconds until expiry (900 = 15 min)
}
```

**Example JSON:**
```json
{
  "user": {
    "id": "550e8400-e29b-41d4-a716-446655440000",
    "email": "user@example.com",
    "username": "john_doe",
    "created_at": "2024-12-07T10:30:00Z"
  },
  "access_token": "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9...",
  "refresh_token": "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9...",
  "token_type": "Bearer",
  "expires_in": 900
}
```

### SessionAuthResponse

Response after successful session-based login:

```rust
#[derive(Debug, Serialize)]
pub struct SessionAuthResponse {
    pub user: UserResponse,
    pub session_token: String,
    pub expires_at: DateTime<Utc>,
}
```

**Example JSON:**
```json
{
  "user": {
    "id": "550e8400-e29b-41d4-a716-446655440000",
    "email": "user@example.com",
    "username": "john_doe",
    "created_at": "2024-12-07T10:30:00Z"
  },
  "session_token": "a1b2c3d4e5f6...",
  "expires_at": "2024-12-08T10:30:00Z"
}
```

### RefreshTokenRequest

Request body for token refresh:

```rust
#[derive(Debug, Deserialize)]
pub struct RefreshTokenRequest {
    pub refresh_token: String,
}
```

**Example JSON:**
```json
{
  "refresh_token": "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9..."
}
```

### RefreshTokenResponse

Response after token refresh:

```rust
#[derive(Debug, Serialize)]
pub struct RefreshTokenResponse {
    pub access_token: String,
    pub token_type: String,  // "Bearer"
    pub expires_in: i64,     // Seconds (900 = 15 min)
}
```

**Example JSON:**
```json
{
  "access_token": "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9...",
  "token_type": "Bearer",
  "expires_in": 900
}
```

### LoginUser & UserResponse

```rust
#[derive(Debug, Deserialize, Validate)]
pub struct LoginUser {
    #[validate(email)]
    pub email: String,
    pub password: String,
}

#[derive(Debug, Serialize)]
pub struct UserResponse {
    pub id: Uuid,
    pub email: String,
    pub username: String,
    pub created_at: DateTime<Utc>,
}
```

---

## Utilities

### JwtUtils

**File:** `/src/utils/jwt.rs`

Handles JWT token generation and verification:

```rust
pub struct JwtUtils;

impl JwtUtils {
    // Generate new access token (15 minutes)
    pub fn generate_access_token(claims: Claims) 
        -> Result<String, jsonwebtoken::errors::Error>

    // Generate new refresh token (7 days)
    pub fn generate_refresh_token(claims: Claims) 
        -> Result<String, jsonwebtoken::errors::Error>

    // Verify token signature and expiry
    pub fn verify_token(token: &str) 
        -> Result<Claims, jsonwebtoken::errors::Error>

    // Create access token for user
    pub fn create_access_token(
        user_id: Uuid,
        email: String,
        username: String,
    ) -> Result<String, jsonwebtoken::errors::Error>

    // Create refresh token for user
    pub fn create_refresh_token(
        user_id: Uuid,
        email: String,
        username: String,
    ) -> Result<String, jsonwebtoken::errors::Error>

    // Get access token expiry in seconds
    pub fn get_access_token_expiry() -> i64  // Returns 900 (15 min * 60)
}
```

**Constants:**
- `ACCESS_TOKEN_EXPIRY` = 15 minutes
- `REFRESH_TOKEN_EXPIRY` = 10080 minutes (7 days)

**Secret Management:**
Reads JWT secret from `JWT_SECRET` environment variable:
```rust
fn get_secret() -> String {
    env::var("JWT_SECRET").unwrap_or_else(|_| {
        "your-secret-key-change-this-in-production".to_string()
    })
}
```

### SessionUtils

**File:** `/src/utils/session.rs`

Handles session creation, validation, and cleanup:

```rust
pub struct SessionUtils;

impl SessionUtils {
    // Generate random 64-character hex token
    pub fn generate_session_token() -> String

    // Create new session in database (24 hour expiry)
    pub async fn create_session(
        pool: &PgPool,
        user_id: Uuid,
    ) -> Result<Session, sqlx::Error>

    // Check if session token is valid and not expired
    pub async fn validate_session(
        pool: &PgPool,
        session_token: &str,
    ) -> Result<Option<Session>, sqlx::Error>

    // Delete specific session
    pub async fn delete_session(
        pool: &PgPool,
        session_token: &str,
    ) -> Result<bool, sqlx::Error>

    // Delete all sessions for a user (logout all devices)
    pub async fn delete_user_sessions(
        pool: &PgPool,
        user_id: Uuid,
    ) -> Result<u64, sqlx::Error>

    // Cleanup all expired sessions (background job)
    pub async fn cleanup_expired_sessions(pool: &PgPool) 
        -> Result<u64, sqlx::Error>
}
```

**Constants:**
- `SESSION_EXPIRY_HOURS` = 24 hours

**Token Generation:**
Uses cryptographically secure random bytes with hex encoding:
```rust
let random_bytes: [u8; 32] = rand::thread_rng().gen();
hex::encode(random_bytes)  // Results in 64-char hex string
```

---

## Middleware

### JwtAuth Middleware

**File:** `/src/middleware/auth.rs`

Actix middleware for automatic JWT token verification:

```rust
pub struct JwtAuth;

impl<S, B> Transform<S, ServiceRequest> for JwtAuth
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error>,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type InitError = ();
    type Transform = JwtAuthMiddleware<S>;
    type Future = Ready<Result<Self::Transform, Self::InitError>>;

    fn new_transform(&self, service: S) -> Self::Future {
        ready(Ok(JwtAuthMiddleware { service }))
    }
}
```

**Behavior:**
1. Extracts `Authorization: Bearer <token>` header
2. Verifies token signature and expiry using `JwtUtils::verify_token()`
3. Inserts `Claims` into request extensions if valid
4. Returns `401 Unauthorized` if token missing or invalid

**Error Responses:**
```json
{"error": "Missing authorization header"}
```
or
```json
{"error": "Invalid token"}
```

### SessionAuth Middleware

**File:** `/src/middleware/auth.rs`

Actix middleware for automatic session validation:

```rust
pub struct SessionAuth;

impl<S, B> Transform<S, ServiceRequest> for SessionAuth
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error>,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type InitError = ();
    type Transform = SessionAuthMiddleware<S>;
    type Future = Ready<Result<Self::Transform, Self::InitError>>;

    fn new_transform(&self, service: S) -> Self::Future {
        ready(Ok(SessionAuthMiddleware { service }))
    }
}
```

**Behavior:**
1. Reads `session_token` from HTTP-only cookie
2. Validates against database using `SessionUtils::validate_session()`
3. Checks expiration timestamp
4. Allows request if session valid
5. Returns `401 Unauthorized` if token missing or invalid

**Error Responses:**
```json
{"error": "Missing session token"}
```
or
```json
{"error": "Invalid or expired session"}
```

### AuthenticatedUser Extractor

**File:** `/src/middleware/auth.rs`

Helper for extracting claims from request:

```rust
pub struct AuthenticatedUser(pub Claims);

impl FromRequest for AuthenticatedUser {
    type Error = Error;
    type Future = Pin<Box<dyn std::future::Future<Output = Result<Self, Self::Error>>>>;

    fn from_request(req: &HttpRequest, _: &mut actix_web::dev::Payload) 
        -> Self::Future {
        let req = req.clone();
        Box::pin(async move {
            req.extensions()
                .get::<Claims>()
                .cloned()
                .map(AuthenticatedUser)
                .ok_or_else(|| actix_web::error::ErrorUnauthorized("User not authenticated"))
        })
    }
}
```

**Usage in handlers:**
```rust
pub async fn protected_route(user: AuthenticatedUser) -> impl Responder {
    // user.0 contains Claims
    let user_id = user.0.sub;
    let email = user.0.email;
    // ...
}
```

---

## Authentication Endpoints

### 1. Token-Based Login

**Endpoint:** `POST /api/auth/token/login`

**Handler:** `token_login()` in `/src/handlers/auth_handler.rs`

**Description:** Login with email/password, receive JWT tokens.

**Request Body:**
```json
{
  "email": "user@example.com",
  "password": "password123"
}
```

**Success Response (200 OK):**
```json
{
  "user": {
    "id": "550e8400-e29b-41d4-a716-446655440000",
    "email": "user@example.com",
    "username": "john_doe",
    "created_at": "2024-12-07T10:30:00Z"
  },
  "access_token": "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJzdWIiOiI1NTBlODQwMC1lMjliLTQxZDQtYTcxNi00NDY2NTU0NDAwMDAiLCJlbWFpbCI6InVzZXJAZXhhbXBsZS5jb20iLCJ1c2VybmFtZSI6ImpvaG5fZG9lIiwiZXhwIjoxNzAxODk0NzAwLCJpYXQiOjE3MDE4OTQxMDAsInRva2VuX3R5cGUiOiJhY2Nlc3MifQ.signature",
  "refresh_token": "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJzdWIiOiI1NTBlODQwMC1lMjliLTQxZDQtYTcxNi00NDY2NTU0NDAwMDAiLCJlbWFpbCI6InVzZXJAZXhhbXBsZS5jb20iLCJ1c2VybmFtZSI6ImpvaG5fZG9lIiwiZXhwIjoxNzAyNDk5MzAwLCJpYXQiOjE3MDE4OTQxMDAsInRva2VuX3R5cGUiOiJyZWZyZXNoIn0.signature",
  "token_type": "Bearer",
  "expires_in": 900
}
```

**Error Responses:**
- `400 Bad Request` - Invalid input format
  ```json
  {"error": "Invalid login credentials format"}
  ```
- `401 Unauthorized` - Invalid credentials
  ```json
  {"error": "Invalid email or password"}
  ```
- `500 Internal Server Error` - Database/crypto error
  ```json
  {"error": "Database error"}
  ```

**cURL Example:**
```bash
curl -X POST http://localhost:8080/api/auth/token/login \
  -H "Content-Type: application/json" \
  -d '{
    "email": "user@example.com",
    "password": "password123"
  }'
```

**JavaScript Fetch Example:**
```javascript
const response = await fetch('http://localhost:8080/api/auth/token/login', {
  method: 'POST',
  headers: { 'Content-Type': 'application/json' },
  body: JSON.stringify({
    email: 'user@example.com',
    password: 'password123'
  })
});

const data = await response.json();
// Store tokens
localStorage.setItem('access_token', data.access_token);
localStorage.setItem('refresh_token', data.refresh_token);
```

---

### 2. Token Refresh

**Endpoint:** `POST /api/auth/token/refresh`

**Handler:** `refresh_token()` in `/src/handlers/auth_handler.rs`

**Description:** Exchange refresh token for new access token.

**Request Body:**
```json
{
  "refresh_token": "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9..."
}
```

**Success Response (200 OK):**
```json
{
  "access_token": "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.new.token",
  "token_type": "Bearer",
  "expires_in": 900
}
```

**Error Responses:**
- `401 Unauthorized` - Invalid or expired refresh token
  ```json
  {"error": "Invalid or expired refresh token"}
  ```
- `401 Unauthorized` - Wrong token type (access instead of refresh)
  ```json
  {"error": "Invalid token type"}
  ```
- `500 Internal Server Error` - Token generation failed
  ```json
  {"error": "Failed to generate access token"}
  ```

**cURL Example:**
```bash
curl -X POST http://localhost:8080/api/auth/token/refresh \
  -H "Content-Type: application/json" \
  -d '{
    "refresh_token": "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9..."
  }'
```

**JavaScript Fetch Example:**
```javascript
const refreshToken = localStorage.getItem('refresh_token');
const response = await fetch('http://localhost:8080/api/auth/token/refresh', {
  method: 'POST',
  headers: { 'Content-Type': 'application/json' },
  body: JSON.stringify({ refresh_token: refreshToken })
});

const data = await response.json();
localStorage.setItem('access_token', data.access_token);
```

---

### 3. Session-Based Login

**Endpoint:** `POST /api/auth/session/login`

**Handler:** `session_login()` in `/src/handlers/auth_handler.rs`

**Description:** Login with email/password, receive HTTP-only session cookie.

**Request Body:**
```json
{
  "email": "user@example.com",
  "password": "password123"
}
```

**Success Response (200 OK):**
```json
{
  "user": {
    "id": "550e8400-e29b-41d4-a716-446655440000",
    "email": "user@example.com",
    "username": "john_doe",
    "created_at": "2024-12-07T10:30:00Z"
  },
  "session_token": "a1b2c3d4e5f6g7h8i9j0k1l2m3n4o5p6q7r8s9t0",
  "expires_at": "2024-12-08T10:30:00Z"
}
```

**Cookies Set:**
```
Set-Cookie: session_token=a1b2c3d4e5f6g7h8i9j0k1l2m3n4o5p6q7r8s9t0; Path=/; HttpOnly; Max-Age=86400
```

**Error Responses:**
- `400 Bad Request` - Invalid input format
- `401 Unauthorized` - Invalid credentials
- `500 Internal Server Error` - Database/session creation error

**cURL Example:**
```bash
curl -X POST http://localhost:8080/api/auth/session/login \
  -H "Content-Type: application/json" \
  -c cookies.txt \
  -d '{
    "email": "user@example.com",
    "password": "password123"
  }'
```

**JavaScript Fetch Example:**
```javascript
const response = await fetch('http://localhost:8080/api/auth/session/login', {
  method: 'POST',
  headers: { 'Content-Type': 'application/json' },
  credentials: 'include', // Automatically send/receive cookies
  body: JSON.stringify({
    email: 'user@example.com',
    password: 'password123'
  })
});

const data = await response.json();
console.log('Session created:', data.expires_at);
```

---

### 4. Token-Based Logout

**Endpoint:** `POST /api/auth/token/logout`

**Handler:** `token_logout()` in `/src/handlers/auth_handler.rs`

**Description:** Logout from token-based auth (stateless, just acknowledgment).

**Request Body:** None (empty object `{}`)

**Headers Required:**
```
Authorization: Bearer <access_token>
```

**Success Response (200 OK):**
```json
{
  "message": "Successfully logged out"
}
```

**Note:** Token-based logout is stateless. The token remains valid until expiry. For true token invalidation, implement token blacklisting (see Production Recommendations).

**cURL Example:**
```bash
curl -X POST http://localhost:8080/api/auth/token/logout \
  -H "Authorization: Bearer eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9..."
```

**JavaScript Fetch Example:**
```javascript
const accessToken = localStorage.getItem('access_token');
const response = await fetch('http://localhost:8080/api/auth/token/logout', {
  method: 'POST',
  headers: { 'Authorization': `Bearer ${accessToken}` }
});

// Clear local storage
localStorage.removeItem('access_token');
localStorage.removeItem('refresh_token');
```

---

### 5. Session-Based Logout

**Endpoint:** `POST /api/auth/session/logout`

**Handler:** `session_logout()` in `/src/handlers/auth_handler.rs`

**Description:** Logout from session-based auth (deletes session from database).

**Request Body:** None (empty object `{}`)

**Cookies Required:**
```
Cookie: session_token=a1b2c3d4e5f6g7h8i9j0k1l2m3n4o5p6q7r8s9t0
```

**Success Response (200 OK):**
```json
{
  "message": "Successfully logged out"
}
```

**Cookies Cleared:**
```
Set-Cookie: session_token=; Path=/; HttpOnly; Max-Age=0
```

**Error Responses:**
- `401 Unauthorized` - No session token in cookie
  ```json
  {"error": "No session found"}
  ```
- `500 Internal Server Error` - Database delete failed
  ```json
  {"error": "Failed to logout"}
  ```

**cURL Example:**
```bash
curl -X POST http://localhost:8080/api/auth/session/logout \
  -H "Content-Type: application/json" \
  -b cookies.txt \
  -c cookies.txt
```

**JavaScript Fetch Example:**
```javascript
const response = await fetch('http://localhost:8080/api/auth/session/logout', {
  method: 'POST',
  credentials: 'include' // Send cookies
});

const data = await response.json();
console.log(data.message); // "Successfully logged out"
// Cookies automatically cleared by browser
```

---

### 6. Get Current User

**Endpoint:** `POST /api/auth/me`

**Handler:** `get_current_user()` in `/src/handlers/auth_handler.rs`

**Description:** Retrieve current authenticated user information.

**Request Body:** None

**Headers Required (for JWT):**
```
Authorization: Bearer <access_token>
```

Or **Cookies Required (for session):**
```
Cookie: session_token=a1b2c3d4e5f6g7h8i9j0k1l2m3n4o5p6q7r8s9t0
```

**Success Response (200 OK):**
```json
{
  "id": "550e8400-e29b-41d4-a716-446655440000",
  "email": "user@example.com",
  "username": "john_doe",
  "created_at": "2024-12-07T10:30:00Z"
}
```

**Error Responses:**
- `401 Unauthorized` - No token/session or invalid
- `404 Not Found` - User not found in database
- `500 Internal Server Error` - Database error

**cURL Example (JWT):**
```bash
curl -X POST http://localhost:8080/api/auth/me \
  -H "Authorization: Bearer eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9..."
```

**cURL Example (Session):**
```bash
curl -X POST http://localhost:8080/api/auth/me \
  -b cookies.txt
```

**JavaScript Fetch Example (JWT):**
```javascript
const accessToken = localStorage.getItem('access_token');
const response = await fetch('http://localhost:8080/api/auth/me', {
  method: 'POST',
  headers: { 'Authorization': `Bearer ${accessToken}` }
});

const user = await response.json();
console.log('Logged in as:', user.username);
```

**JavaScript Fetch Example (Session):**
```javascript
const response = await fetch('http://localhost:8080/api/auth/me', {
  method: 'POST',
  credentials: 'include'
});

const user = await response.json();
console.log('Logged in as:', user.username);
```

---

## Configuration

### Environment Variables

Create a `.env` file in the project root:

```env
# Database
DATABASE_URL=postgresql://user:password@localhost:5432/actix_store

# Server
SERVER_HOST=127.0.0.1
SERVER_PORT=8080

# JWT Secret (Change in production!)
JWT_SECRET=your-super-secret-key-min-32-chars-recommended

# Email (optional)
SMTP_HOST=smtp.gmail.com
SMTP_PORT=587
SMTP_USERNAME=your-email@gmail.com
SMTP_PASSWORD=your-app-password
SMTP_FROM=noreply@example.com

# Logging
RUST_LOG=info,actix_web=info
```

### Required Dependencies

All dependencies in `Cargo.toml`:

```toml
[dependencies]
# Web framework
actix-web = "4.9"
actix-rt = "2.10"
actix-cors = "0.7"

# Database
sqlx = { version = "0.8", features = ["runtime-tokio-native-tls", "postgres", "uuid", "chrono", "migrate"] }
tokio = { version = "1", features = ["full"] }

# Serialization
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"

# Validation
validator = { version = "0.18", features = ["derive"] }

# Password hashing
bcrypt = "0.15"

# UUID
uuid = { version = "1.10", features = ["v4", "serde"] }

# DateTime
chrono = { version = "0.4", features = ["serde"] }

# JWT
jsonwebtoken = "9.3"

# Async
futures = "0.3"

# Random
rand = "0.8"
hex = "0.4"

# Time for cookies
time = "0.3"

# Logging
env_logger = "0.11"
log = "0.4"

# Environment
dotenv = "0.15"
config = "0.14"
```

---

## Usage Examples

### Complete JWT Authentication Flow

#### 1. Register User

```bash
curl -X POST http://localhost:8080/api/register \
  -H "Content-Type: application/json" \
  -d '{
    "email": "newuser@example.com",
    "username": "newuser",
    "password": "securepassword123"
  }'
```

Response:
```json
{
  "id": "550e8400-e29b-41d4-a716-446655440000",
  "email": "newuser@example.com",
  "username": "newuser",
  "created_at": "2024-12-07T15:30:00Z"
}
```

#### 2. Login and Get Tokens

```bash
curl -X POST http://localhost:8080/api/auth/token/login \
  -H "Content-Type: application/json" \
  -d '{
    "email": "newuser@example.com",
    "password": "securepassword123"
  }'
```

Response:
```json
{
  "user": {...},
  "access_token": "eyJ...",
  "refresh_token": "eyJ...",
  "token_type": "Bearer",
  "expires_in": 900
}
```

Store both tokens (access in memory, refresh in secure storage).

#### 3. Make Authenticated Request

```bash
curl -X POST http://localhost:8080/api/auth/me \
  -H "Authorization: Bearer eyJ..."
```

#### 4. Refresh Token When Expired

```bash
curl -X POST http://localhost:8080/api/auth/token/refresh \
  -H "Content-Type: application/json" \
  -d '{
    "refresh_token": "eyJ..."
  }'
```

#### 5. Logout

```bash
curl -X POST http://localhost:8080/api/auth/token/logout \
  -H "Authorization: Bearer eyJ..."
```

---

### Complete Session Authentication Flow

#### 1. Register User

```bash
curl -X POST http://localhost:8080/api/register \
  -H "Content-Type: application/json" \
  -d '{
    "email": "sessionuser@example.com",
    "username": "sessionuser",
    "password": "securepassword123"
  }'
```

#### 2. Login and Get Session

```bash
curl -X POST http://localhost:8080/api/auth/session/login \
  -H "Content-Type: application/json" \
  -c cookies.txt \
  -d '{
    "email": "sessionuser@example.com",
    "password": "securepassword123"
  }'
```

Cookies automatically saved to `cookies.txt`.

#### 3. Make Authenticated Request

```bash
curl -X POST http://localhost:8080/api/auth/me \
  -b cookies.txt
```

Cookies automatically sent with request.

#### 4. Logout

```bash
curl -X POST http://localhost:8080/api/auth/session/logout \
  -b cookies.txt \
  -c cookies.txt
```

---

### JavaScript Frontend Examples

#### JWT Authentication

```javascript
// authentication.js
class JwtAuthService {
  constructor() {
    this.accessToken = localStorage.getItem('access_token');
    this.refreshToken = localStorage.getItem('refresh_token');
  }

  async login(email, password) {
    const response = await fetch('http://localhost:8080/api/auth/token/login', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ email, password })
    });

    if (!response.ok) {
      throw new Error('Login failed');
    }

    const data = await response.json();
    this.accessToken = data.access_token;
    this.refreshToken = data.refresh_token;
    
    localStorage.setItem('access_token', this.accessToken);
    localStorage.setItem('refresh_token', this.refreshToken);
    
    return data;
  }

  async refreshAccessToken() {
    const response = await fetch('http://localhost:8080/api/auth/token/refresh', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ refresh_token: this.refreshToken })
    });

    if (!response.ok) {
      // Refresh token expired, require re-login
      this.logout();
      throw new Error('Session expired');
    }

    const data = await response.json();
    this.accessToken = data.access_token;
    localStorage.setItem('access_token', this.accessToken);
    
    return data;
  }

  async fetchWithAuth(url, options = {}) {
    options.headers = {
      ...options.headers,
      'Authorization': `Bearer ${this.accessToken}`
    };

    let response = await fetch(url, options);

    // If token expired, refresh and retry
    if (response.status === 401) {
      try {
        await this.refreshAccessToken();
        options.headers['Authorization'] = `Bearer ${this.accessToken}`;
        response = await fetch(url, options);
      } catch (error) {
        this.logout();
        throw error;
      }
    }

    return response;
  }

  async getCurrentUser() {
    const response = await this.fetchWithAuth(
      'http://localhost:8080/api/auth/me',
      { method: 'POST' }
    );

    if (!response.ok) {
      throw new Error('Failed to get current user');
    }

    return response.json();
  }

  logout() {
    this.accessToken = null;
    this.refreshToken = null;
    localStorage.removeItem('access_token');
    localStorage.removeItem('refresh_token');
  }

  isAuthenticated() {
    return !!this.accessToken;
  }
}

// Usage
const auth = new JwtAuthService();

// Login
await auth.login('user@example.com', 'password');

// Make authenticated request
const user = await auth.getCurrentUser();
console.log('Current user:', user);

// Logout
auth.logout();
```

---

#### Session Authentication (React Example)

```javascript
// useSessionAuth.js
import { useEffect, useState } from 'react';

export function useSessionAuth() {
  const [user, setUser] = useState(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState(null);

  useEffect(() => {
    fetchCurrentUser();
  }, []);

  async function fetchCurrentUser() {
    try {
      const response = await fetch('http://localhost:8080/api/auth/me', {
        method: 'POST',
        credentials: 'include' // Send cookies
      });

      if (response.ok) {
        const userData = await response.json();
        setUser(userData);
      }
    } catch (err) {
      setError(err.message);
    } finally {
      setLoading(false);
    }
  }

  async function login(email, password) {
    setLoading(true);
    try {
      const response = await fetch('http://localhost:8080/api/auth/session/login', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        credentials: 'include', // Receive cookies
        body: JSON.stringify({ email, password })
      });

      if (!response.ok) {
        throw new Error('Login failed');
      }

      const data = await response.json();
      setUser(data.user);
      return data;
    } catch (err) {
      setError(err.message);
      throw err;
    } finally {
      setLoading(false);
    }
  }

  async function logout() {
    try {
      await fetch('http://localhost:8080/api/auth/session/logout', {
        method: 'POST',
        credentials: 'include'
      });
      setUser(null);
    } catch (err) {
      setError(err.message);
    }
  }

  return { user, loading, error, login, logout };
}

// Usage in component
function LoginPage() {
  const { user, login } = useSessionAuth();
  const [email, setEmail] = useState('');
  const [password, setPassword] = useState('');

  if (user) {
    return <div>Welcome, {user.username}!</div>;
  }

  return (
    <form onSubmit={async (e) => {
      e.preventDefault();
      await login(email, password);
    }}>
      <input
        type="email"
        value={email}
        onChange={(e) => setEmail(e.target.value)}
        placeholder="Email"
      />
      <input
        type="password"
        value={password}
        onChange={(e) => setPassword(e.target.value)}
        placeholder="Password"
      />
      <button type="submit">Login</button>
    </form>
  );
}
```

---

## Security Features

### 1. Password Hashing

- **Algorithm:** bcrypt with automatic salt generation
- **Cost Factor:** Default (currently 12)
- **Never stored:** Plaintext passwords never stored in database
- **Verification:** Safe comparison prevents timing attacks

```rust
// Hashing (during registration)
let password_hash = bcrypt::hash(&password, bcrypt::DEFAULT_COST)?;

// Verification (during login)
let is_valid = bcrypt::verify(&password, &stored_hash)?;
```

### 2. JWT Token Security

- **Algorithm:** HS256 (HMAC with SHA-256)
- **Secret Key:** 256-bit recommended (change in production!)
- **Signature Verification:** Checked on every request
- **Expiry Validation:** Tokens expire and require refresh
- **Claims:** Subject, email, username, timestamps, type

### 3. Session Token Security

- **Generation:** Cryptographically secure random 256 bits (64 hex chars)
- **Storage:** Hashed in database (NO - tokens are stored as-is for validation)
- **Delivery:** HTTP-only cookies (JS cannot access)
- **Transport:** HTTPS only in production
- **Expiry:** Automatic cleanup of expired sessions

### 4. HTTP-Only Cookies

Session cookies are HTTP-only:
```
Set-Cookie: session_token=...; Path=/; HttpOnly; Secure; SameSite=Strict
```

- **HttpOnly:** JavaScript cannot access, prevents XSS token theft
- **Secure:** Only sent over HTTPS (add in production)
- **SameSite:** Prevents CSRF attacks
- **Path=/** : Available to entire application

### 5. Input Validation

All authentication inputs are validated:

```rust
#[derive(Deserialize, Validate)]
pub struct LoginUser {
    #[validate(email)]
    pub email: String,           // Valid email format
    pub password: String,        // Required, no length check on input
}

#[derive(Deserialize, Validate)]
pub struct RegisterUser {
    #[validate(email)]
    pub email: String,           // Valid email format
    #[validate(length(min = 3, max = 50))]
    pub username: String,        // 3-50 chars
    #[validate(length(min = 8))]
    pub password: String,        // Minimum 8 chars
}
```

### 6. CORS Configuration

```rust
let cors = Cors::default()
    .allow_any_origin()
    .allow_any_method()
    .allow_any_header()
    .max_age(3600);
```

**Production Note:** Restrict origins and methods as needed.

### 7. Database Security

- **Parameterized Queries:** SQLx prevents SQL injection
- **Unique Constraints:** Email and username uniqueness enforced
- **Foreign Keys:** Cascade deletes for data integrity
- **Indexes:** Efficient queries prevent information leakage through timing

### 8. Error Messages

Generic error messages prevent user enumeration:
```json
{"error": "Invalid email or password"}
```

Not: "User not found" or "Password incorrect"

---

## Production Recommendations

### 1. Environment Configuration

```env
# Production JWT Secret - Generate securely!
JWT_SECRET=$(openssl rand -hex 32)

# Enable HTTPS
SERVER_HOST=0.0.0.0
SERVER_PORT=443

# Strict CORS
CORS_ORIGIN=https://yourdomain.com

# Database pooling
DATABASE_MAX_CONNECTIONS=20

# Logging
RUST_LOG=warn
```

### 2. JWT Improvements

**Token Blacklisting (for immediate logout):**

Create a `token_blacklist` table:
```sql
CREATE TABLE token_blacklist (
    id UUID PRIMARY KEY,
    token_hash VARCHAR(255) UNIQUE NOT NULL,
    expires_at TIMESTAMP WITH TIME ZONE NOT NULL,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX idx_blacklist_expires ON token_blacklist(expires_at);
```

Check on verification:
```rust
pub fn verify_token(token: &str) -> Result<Claims, Error> {
    // ... existing verification ...
    
    let token_hash = sha256::digest(token);
    if is_blacklisted(&token_hash).await? {
        return Err("Token has been revoked");
    }
    
    Ok(claims)
}
```

Add blacklist on logout:
```rust
pub async fn token_logout(claims: AuthenticatedUser) -> impl Responder {
    let token_hash = sha256::digest(&token);
    sqlx::query(
        "INSERT INTO token_blacklist (id, token_hash, expires_at) VALUES (...)"
    ).execute(pool).await?;
    
    HttpResponse::Ok().json(json!({"message": "Logged out"}))
}
```

### 3. Session Improvements

**Automatic Session Cleanup:**

Add background task to clean expired sessions:
```rust
// In main.rs
tokio::spawn(async move {
    loop {
        tokio::time::sleep(Duration::from_secs(3600)).await; // Every hour
        if let Err(e) = SessionUtils::cleanup_expired_sessions(&pool).await {
            log::error!("Failed to cleanup sessions: {}", e);
        }
    }
});
```

**Device Session Management:**

Track device info in sessions:
```sql
ALTER TABLE sessions ADD COLUMN user_agent VARCHAR(500);
ALTER TABLE sessions ADD COLUMN ip_address INET;
```

Allow users to manage active sessions:
```rust
pub async fn get_active_sessions(
    pool: web::Data<PgPool>,
    user: AuthenticatedUser
) -> impl Responder {
    sqlx::query_as::<_, Session>(
        "SELECT * FROM sessions WHERE user_id = $1 AND expires_at > NOW()"
    )
    .bind(user.0.sub)
    .fetch_all(&**pool)
    .await
}
```

### 4. Rate Limiting

Add rate limiting to prevent brute force:

```rust
// Add to dependencies
// governor = "0.6"

use governor::{Quota, RateLimiter};
use std::net::IpAddr;

let limiter = RateLimiter::direct(Quota::per_second(
    std::num::NonZeroU32::new(10).unwrap()
));

pub async fn token_login(
    ip: web::Data<IpAddr>,
    // ...
) -> impl Responder {
    if limiter.check().is_err() {
        return HttpResponse::TooManyRequests()
            .json(json!({"error": "Too many login attempts"}));
    }
    // ... continue with login
}
```

### 5. HTTPS Configuration

```rust
use actix_web::HttpServer;
use rustls::{ServerConfig, NoClientAuth};
use std::fs;

let mut config = ServerConfig::new(NoClientAuth::new());
let cert_file = &mut std::io::BufReader::new(fs::File::open("cert.pem")?);
let key_file = &mut std::io::BufReader::new(fs::File::open("key.pem")?);

config.set_single_cert(
    rustls_pemfile::certs(cert_file)?,
    rustls_pemfile::pkcs8_private_keys(key_file)?[0].clone(),
)?;

HttpServer::new(|| { /* app */ })
    .bind_rustls("0.0.0.0:443", config)?
    .run()
    .await
```

### 6. CORS Hardening

```rust
let cors = Cors::default()
    .allowed_origin("https://yourdomain.com")
    .allowed_methods(vec!["GET", "POST"])
    .allowed_headers(vec!["Authorization", "Content-Type"])
    .supports_credentials()
    .max_age(3600);
```

### 7. Logging & Monitoring

```rust
// Log authentication events
log::info!("User {} logged in from {}", user.email, remote_addr);
log::warn!("Failed login attempt for {}", email);
log::error!("Session creation failed for user {}", user_id);

// Monitor metrics
// - Failed login attempts per IP
// - Token refresh rate
// - Active session count
// - Average session duration
```

### 8. Security Headers

```rust
pub async fn add_security_headers(
    req: HttpRequest,
    srv: ServiceRequest,
    service: S,
) -> Result<ServiceResponse<B>, Error>
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error>,
{
    let mut res = srv.into_response(
        HttpResponse::Ok().finish().map_into_right_body()
    );

    res.headers_mut().insert(
        header::STRICT_TRANSPORT_SECURITY,
        "max-age=31536000; includeSubDomains".parse()?,
    );
    res.headers_mut().insert(
        "X-Content-Type-Options",
        "nosniff".parse()?,
    );
    res.headers_mut().insert(
        "X-Frame-Options",
        "DENY".parse()?,
    );

    Ok(res)
}
```

---

## Architecture Decisions

### 1. Dual Authentication Methods

**Why both JWT and Session?**

| Aspect | JWT | Session |
|--------|-----|---------|
| API-First | ✓ Excellent | Limited |
| Traditional Web | Limited | ✓ Excellent |
| Mobile Apps | ✓ Native | Limited |
| CORS Friendly | ✓ Yes | Requires credentials |
| Stateless | ✓ Yes | No (DB required) |
| Logout Instant | No | ✓ Yes |
| Refresh Automatic | Manual | Automatic |
| Cookie XSS Risk | N/A | HTTP-only safe |

**Decision:** Support both for flexibility. Applications choose their preference.

### 2. Separate Endpoints

Rather than accepting both auth methods on single endpoints:
- `/auth/token/login` - JWT only
- `/auth/session/login` - Session only
- `/auth/token/refresh` - JWT only
- `/auth/token/logout` - JWT only
- `/auth/session/logout` - Session only

**Benefits:**
- Clear separation of concerns
- Easier to understand flows
- Different response formats
- Simpler middleware logic
- Better for API documentation

### 3. Access + Refresh Token Pattern

**Why not single JWT?**

Single long-lived token:
- ✗ Can't revoke except blacklisting
- ✗ Wide window of compromise
- ✗ Larger token size (sent on every request)

Two-token pattern:
- ✓ Short access token (15 min) → small, fast
- ✓ Long refresh token (7 days) → kept secure
- ✓ Compromised access token = 15 min exposure
- ✓ Refresh requires both tokens (safer)
- ✓ Better UX (automatic refresh)

### 4. HTTP-Only Cookies for Sessions

**Why HTTP-only?**

- ✓ Protects against XSS token theft
- ✓ Browser automatic handling
- ✗ Requires HTTPS in production
- ✗ Cannot access from JS (intentional)

**Why not localStorage for JWT?**

- ✓ Allows JS access (for custom auth logic)
- ✗ Vulnerable to XSS attacks
- ✗ Not automatically cleared

**Recommendation:** Use HTTP-only cookies for sessions, localStorage only if absolutely needed for JWT.

### 5. Session Token Generation

256-bit random tokens instead of UUID:

```
UUID: 128 bits (36 chars with dashes)
Random: 256 bits (64 hex chars)
```

**Why random over UUID?**

- ✓ More entropy (256 vs 128 bits)
- ✓ Cryptographically secure generation
- ✓ Harder to predict
- ✓ Follows session token best practices

### 6. Database-Backed Sessions

**Why database instead of JWT sessions?**

JWT Sessions:
- ✓ Stateless (no DB query)
- ✗ Can't revoke immediately
- ✗ No device tracking
- ✗ No user "sign out all devices"

Database Sessions:
- ✓ Instant revocation
- ✓ Device management
- ✓ Sign out all devices
- ✓ Activity tracking
- ✗ Requires DB query per request

**Compromise:** Serve both patterns for different needs.

---

## File Structure

```
src/
├── models/
│   ├── auth.rs              # Claims, TokenType, Session, responses
│   ├── user.rs              # User, LoginUser, RegisterUser, UserResponse
│   ├── product.rs           # Product models
│   └── mod.rs              # Module exports
├── utils/
│   ├── jwt.rs              # JwtUtils - token generation and verification
│   ├── session.rs          # SessionUtils - session management
│   └── mod.rs              # Module exports
├── middleware/
│   ├── auth.rs             # JwtAuth, SessionAuth, AuthenticatedUser
│   ├── logging.rs          # Request logging
│   └── mod.rs              # Module exports
├── handlers/
│   ├── auth_handler.rs     # All 6 authentication endpoints
│   ├── user_handler.rs     # User endpoints
│   ├── product_handler.rs  # Product endpoints
│   ├── health_handler.rs   # Health check
│   └── mod.rs              # Module exports
├── services/
│   ├── email_service.rs    # Email sending
│   └── mod.rs              # Module exports
├── db.rs                    # Database pool and migrations
└── main.rs                 # Server setup and routing

migrations/
├── 001_create_users_table.sql        # Users table
├── 002_create_products_table.sql     # Products table
└── 003_create_sessions_table.sql     # Sessions table

docs/
└── AUTHENTICATION.md        # This file
```

### Key Files for Authentication

1. **`src/models/auth.rs`** - All auth data structures
2. **`src/utils/jwt.rs`** - Token generation/verification
3. **`src/utils/session.rs`** - Session CRUD operations
4. **`src/middleware/auth.rs`** - Authentication middleware
5. **`src/handlers/auth_handler.rs`** - 6 auth endpoints
6. **`migrations/003_create_sessions_table.sql`** - Session schema

---

## Troubleshooting

### Token Issues

#### "Invalid token" error

**Causes:**
1. Token has expired
2. JWT_SECRET changed since token was issued
3. Token was manually modified
4. Token type mismatch (using access for refresh)

**Solutions:**
```bash
# Refresh token if expired
curl -X POST http://localhost:8080/api/auth/token/refresh \
  -H "Content-Type: application/json" \
  -d '{"refresh_token": "..."}'

# Check JWT_SECRET matches
echo $JWT_SECRET

# Re-login for new tokens
curl -X POST http://localhost:8080/api/auth/token/login \
  -d '{"email": "...", "password": "..."}'
```

#### "Missing authorization header"

**Cause:** No `Authorization: Bearer <token>` header sent

**Solution:**
```bash
curl -X POST http://localhost:8080/api/auth/me \
  -H "Authorization: Bearer YOUR_TOKEN_HERE"
```

#### Token refresh returns "Invalid token type"

**Cause:** Using access token to refresh (access tokens can't be refreshed)

**Solution:** Use refresh token:
```bash
# WRONG - using access token
curl -X POST http://localhost:8080/api/auth/token/refresh \
  -d '{"refresh_token": "access_token_value"}'

# RIGHT - using refresh token
curl -X POST http://localhost:8080/api/auth/token/refresh \
  -d '{"refresh_token": "refresh_token_value"}'
```

---

### Session Issues

#### "Missing session token" error

**Cause:** No `session_token` cookie sent with request

**Solution:**
```bash
# Save cookies to file
curl -X POST http://localhost:8080/api/auth/session/login \
  -d '{"email": "...", "password": "..."}' \
  -c cookies.txt

# Send cookies with request
curl -X POST http://localhost:8080/api/auth/me \
  -b cookies.txt
```

**JavaScript:**
```javascript
// Enable credentials to send cookies
fetch(url, {
  credentials: 'include'  // IMPORTANT!
})
```

#### "Invalid or expired session" error

**Cause:** Session token is invalid or expired (24 hours)

**Solution:**
1. Login again to get new session
2. Check server time is correct
3. Database connection is working

```bash
# Re-login
curl -X POST http://localhost:8080/api/auth/session/login \
  -c cookies.txt \
  -d '{"email": "...", "password": "..."}'
```

---

### Database Issues

#### "Database error" during login

**Causes:**
1. DATABASE_URL not set or incorrect
2. PostgreSQL not running
3. Database doesn't exist
4. Migrations not run

**Solutions:**
```bash
# Check DATABASE_URL
echo $DATABASE_URL

# Verify PostgreSQL is running
psql -U postgres -d actix_store -c "SELECT 1;"

# Run migrations manually
sqlx migrate run

# Check database exists
psql -l | grep actix_store

# Check tables exist
psql -U user -d actix_store -c "\dt"
```

#### "UNIQUE constraint violation"

**Cause:** Email or username already exists

**Solution:**
```bash
# Use unique email for registration
curl -X POST http://localhost:8080/api/register \
  -d '{"email": "unique.email@example.com", ...}'

# Or check existing user
psql -U user -d actix_store \
  -c "SELECT email, username FROM users WHERE email = '...';"
```

---

### Password Issues

#### "Password verification error"

**Cause:** Password hashing/verification failed (rare)

**Solutions:**
```bash
# Ensure bcrypt is working
cargo build

# Check password meets requirements (min 8 chars for registration)
# Try simple password: "password123"

# Check password_hash column contains valid bcrypt hash
psql -c "SELECT password_hash FROM users LIMIT 1;"
```

#### "Invalid email or password"

**This is intentionally vague for security!**

**Actually check:**
1. Email is registered
   ```bash
   psql -c "SELECT * FROM users WHERE email = '...';"
   ```
2. Password is correct
   ```bash
   # Only you would know this
   ```

---

### CORS Issues

#### "CORS policy: Response to preflight request doesn't pass"

**Cause:** Missing CORS headers in response

**Solution:** Verify CORS configuration in `main.rs`:
```rust
let cors = Cors::default()
    .allow_any_origin()          // Or specific origin
    .allow_any_method()          // Or specific methods
    .allow_any_header()          // Or specific headers
    .supports_credentials()       // For session cookies
    .max_age(3600);
```

**For credentials (cookies):**
```javascript
// Must include credentials option
fetch(url, {
  method: 'POST',
  credentials: 'include'  // Include cookies
})
```

---

### Environment Issues

#### JWT_SECRET not being read

**Cause:** .env file not loaded or wrong path

**Solution:**
```bash
# Check .env exists in project root
ls -la .env

# Verify content
cat .env | grep JWT_SECRET

# Load in shell manually
export JWT_SECRET="your-secret"

# Restart server
cargo run
```

#### SERVER_HOST/SERVER_PORT not working

**Cause:** Invalid format or already in use

**Solution:**
```bash
# Valid formats
SERVER_HOST=127.0.0.1
SERVER_HOST=0.0.0.0        # Listen on all interfaces
SERVER_PORT=8080           # Must be number

# Check port is free
netstat -an | grep 8080

# Use different port
SERVER_PORT=8081
```

---

### Performance Issues

#### Slow login responses

**Causes:**
1. Bcrypt is slow on purpose (prevents brute force)
2. Database is slow
3. JWT_SECRET generation is slow

**Solutions:**
```bash
# Check database performance
time psql -c "SELECT * FROM users LIMIT 1;"

# Monitor CPU during login
top  # Watch for "bcrypt" process

# Expected: 100-500ms for login (bcrypt + DB)
```

#### High memory usage

**Cause:** Expired sessions accumulating in database

**Solution:** Run session cleanup:
```rust
// In background task
SessionUtils::cleanup_expired_sessions(&pool).await
```

---

### Logging & Debugging

#### Enable detailed logs

```bash
export RUST_LOG=debug,actix_web=debug
cargo run
```

**Look for:**
```
[2024-12-07T10:30:00Z DEBUG actix_web::middleware::logger] ...
[2024-12-07T10:30:01Z INFO auth_handler] User login successful
[2024-12-07T10:30:02Z ERROR jwt] Token verification failed
```

#### Get token details

Decode JWT tokens at https://jwt.io/:

1. Copy token from response
2. Paste into jwt.io
3. Check:
   - Expiration time (`exp`)
   - Issued time (`iat`)
   - Token type (`token_type`)
   - User ID (`sub`)

---

### Testing

#### Test authentication flow

```bash
#!/bin/bash

# 1. Register
REGISTER=$(curl -s -X POST http://localhost:8080/api/register \
  -H "Content-Type: application/json" \
  -d '{
    "email": "test@example.com",
    "username": "testuser",
    "password": "testpass123"
  }')
echo "Register: $REGISTER"

# 2. Login
LOGIN=$(curl -s -X POST http://localhost:8080/api/auth/token/login \
  -H "Content-Type: application/json" \
  -d '{
    "email": "test@example.com",
    "password": "testpass123"
  }')
echo "Login: $LOGIN"

# Extract tokens
ACCESS=$(echo $LOGIN | jq -r '.access_token')
REFRESH=$(echo $LOGIN | jq -r '.refresh_token')

# 3. Get user
USER=$(curl -s -X POST http://localhost:8080/api/auth/me \
  -H "Authorization: Bearer $ACCESS")
echo "User: $USER"

# 4. Refresh token
REFRESHED=$(curl -s -X POST http://localhost:8080/api/auth/token/refresh \
  -H "Content-Type: application/json" \
  -d "{\"refresh_token\": \"$REFRESH\"}")
echo "Refreshed: $REFRESHED"

# 5. Logout
LOGOUT=$(curl -s -X POST http://localhost:8080/api/auth/token/logout \
  -H "Authorization: Bearer $ACCESS")
echo "Logout: $LOGOUT"
```

Save as `test_auth.sh` and run:
```bash
chmod +x test_auth.sh
./test_auth.sh
```

---

## Summary

This authentication system provides:

1. **Flexibility** - Choose JWT or sessions based on needs
2. **Security** - Bcrypt, JWT signatures, HTTP-only cookies
3. **Best Practices** - Access + refresh pattern, proper validation
4. **Production-Ready** - Error handling, logging, configuration
5. **Developer-Friendly** - Clear endpoints, good documentation

For questions or issues, refer to the troubleshooting section or examine the source code in the file structure listed above.

**Last Updated:** 2024-12-07
**Version:** 1.0
**Tested with:** Actix-web 4.9, SQLx 0.8, jsonwebtoken 9.3
