# Actix-Web Store Demo

A comprehensive ActixWeb demo application demonstrating modern Rust web development practices. This project serves as a learning resource for building production-ready web applications with ActixWeb, featuring Docker containerization, PostgreSQL database, and email functionality.

## Features

- **RESTful API** with full CRUD operations
- **PostgreSQL Database** with SQLx for type-safe queries
- **User Authentication** with bcrypt password hashing
- **Email Integration** using MailHog for testing
- **Request Validation** with the validator crate
- **Custom Middleware** for logging and monitoring
- **CORS Support** for cross-origin requests
- **Docker Compose** setup for easy deployment
- **Database Migrations** with SQLx
- **Structured Error Handling**

## Project Structure

```
actix/
├── src/
│   ├── handlers/          # Request handlers
│   │   ├── product_handler.rs
│   │   ├── user_handler.rs
│   │   └── health_handler.rs
│   ├── models/            # Data models
│   │   ├── product.rs
│   │   └── user.rs
│   ├── services/          # Business logic
│   │   └── email_service.rs
│   ├── middleware/        # Custom middleware
│   │   └── logging.rs
│   ├── db.rs             # Database connection
│   └── main.rs           # Application entry point
├── migrations/           # SQL migrations
├── docker-compose.yml    # Docker services
├── Dockerfile           # App container
└── Cargo.toml          # Dependencies

```

## Prerequisites

- [Rust](https://rustup.rs/) (1.75 or later)
- [Docker](https://www.docker.com/get-started) and Docker Compose
- [Git](https://git-scm.com/)

## Getting Started

### 1. Clone and Setup

```bash
cd E:\dev\zed_projects\learning\actix
cp .env.example .env
```

### 2. Run with Docker Compose

Start all services (PostgreSQL, MailHog, Web Server):

```bash
docker-compose up -d
```

This will start:
- **PostgreSQL** on port 5432
- **MailHog SMTP** on port 1025
- **MailHog Web UI** on http://localhost:8025
- **Actix Web API** on http://localhost:8080
- **Adminer (DB UI)** on http://localhost:8081

### 3. Run Locally (Alternative)

If you prefer to run the app locally without Docker:

```bash
# Start only database and mail services
docker-compose up -d postgres mailhog

# Run the application
cargo run
```

## API Endpoints

### Health Check
```bash
GET /health
```

### Products

```bash
# Get all products
GET /api/products

# Get product by ID
GET /api/products/{id}

# Get products by category
GET /api/products/category/{category}

# Create product
POST /api/products
Content-Type: application/json

{
  "name": "Laptop",
  "description": "High-performance laptop",
  "price": 999.99,
  "stock": 50,
  "category": "Electronics"
}

# Update product
PUT /api/products/{id}
Content-Type: application/json

{
  "name": "Updated Laptop",
  "price": 899.99
}

# Delete product
DELETE /api/products/{id}
```

### Authentication

```bash
# Register new user
POST /api/auth/register
Content-Type: application/json

{
  "email": "user@example.com",
  "username": "johndoe",
  "password": "securepassword123"
}

# Login
POST /api/auth/login
Content-Type: application/json

{
  "email": "user@example.com",
  "password": "securepassword123"
}

# Get user by ID
GET /api/users/{id}
```

## Testing the API

### Using curl

```bash
# Health check
curl http://localhost:8080/health

# Create a product
curl -X POST http://localhost:8080/api/products \
  -H "Content-Type: application/json" \
  -d '{
    "name": "Wireless Mouse",
    "description": "Ergonomic wireless mouse",
    "price": 29.99,
    "stock": 100,
    "category": "Electronics"
  }'

# Register a user
curl -X POST http://localhost:8080/api/auth/register \
  -H "Content-Type: application/json" \
  -d '{
    "email": "test@example.com",
    "username": "testuser",
    "password": "password123"
  }'
```

### Using HTTPie

```bash
# Install httpie: pip install httpie

# Create a product
http POST localhost:8080/api/products \
  name="Gaming Keyboard" \
  description="RGB mechanical keyboard" \
  price:=79.99 \
  stock:=25 \
  category="Electronics"

# Get all products
http GET localhost:8080/api/products
```

## Key Learning Concepts

### 1. ActixWeb Server Setup
See `src/main.rs:18-62` for server configuration with:
- Application state (database pool, services)
- Middleware stack (CORS, logging)
- Route configuration

### 2. Database Operations
See `src/handlers/product_handler.rs` for:
- SQLx async queries
- Error handling
- Type-safe database interactions

### 3. Request Validation
See `src/models/product.rs:19-30` for:
- Serde deserialization
- Validator constraints
- Custom validation logic

### 4. Email Service
See `src/services/email_service.rs` for:
- SMTP integration
- HTML email templates
- Async email sending

### 5. Custom Middleware
See `src/middleware/logging.rs` for:
- Request/response logging
- Timing metrics
- Middleware implementation pattern

### 6. Password Security
See `src/handlers/user_handler.rs:14-70` for:
- Bcrypt password hashing
- Secure authentication flow
- Password verification

## Development Tools

### Database Management
Access Adminer at http://localhost:8081
- System: PostgreSQL
- Server: postgres
- Username: actix_user
- Password: actix_password
- Database: actix_store

### Email Testing
View sent emails at http://localhost:8025 (MailHog UI)

### Logs
```bash
# View application logs
docker-compose logs -f web

# View all service logs
docker-compose logs -f
```

## Environment Variables

| Variable | Description | Default |
|----------|-------------|---------|
| DATABASE_URL | PostgreSQL connection string | postgres://actix_user:actix_password@localhost:5432/actix_store |
| SERVER_HOST | Server bind address | 127.0.0.1 |
| SERVER_PORT | Server port | 8080 |
| SMTP_HOST | SMTP server hostname | localhost |
| SMTP_PORT | SMTP server port | 1025 |
| FROM_EMAIL | Email sender address | noreply@actix-store.com |
| RUST_LOG | Log level | info |

## Database Migrations

Migrations are automatically run on application startup. To manually manage migrations:

```bash
# Install sqlx-cli
cargo install sqlx-cli --features postgres

# Create a new migration
sqlx migrate add migration_name

# Run migrations
sqlx migrate run

# Revert last migration
sqlx migrate revert
```

## Stopping Services

```bash
# Stop all services
docker-compose down

# Stop and remove volumes (clears database)
docker-compose down -v
```

## Building for Production

```bash
# Build optimized binary
cargo build --release

# Run production build
./target/release/actix-store-demo
```

## Next Steps for Learning

1. **Add JWT Authentication**: Implement token-based authentication
2. **Add Pagination**: Implement cursor or offset pagination for products
3. **Add File Upload**: Handle product image uploads
4. **Add WebSockets**: Real-time notifications
5. **Add Redis Caching**: Cache frequently accessed data
6. **Add Tests**: Unit and integration tests with actix-test
7. **Add API Documentation**: Swagger/OpenAPI integration
8. **Add Rate Limiting**: Protect endpoints from abuse

## Troubleshooting

### Database Connection Issues
```bash
# Check if PostgreSQL is running
docker-compose ps

# View PostgreSQL logs
docker-compose logs postgres
```

### Port Already in Use
If port 8080 is already in use, change `SERVER_PORT` in `.env`:
```
SERVER_PORT=3000
```

### Migration Errors
```bash
# Reset database
docker-compose down -v
docker-compose up -d
```

## Resources

- [ActixWeb Documentation](https://actix.rs/docs/)
- [SQLx Documentation](https://github.com/launchbadge/sqlx)
- [Rust Book](https://doc.rust-lang.org/book/)
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/)

## License

MIT License - Feel free to use this project for learning purposes.
