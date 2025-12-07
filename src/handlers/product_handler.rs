use actix_web::{delete, get, post, put, web, HttpResponse, Responder};
use sqlx::PgPool;
use uuid::Uuid;
use validator::Validate;

use crate::models::{CreateProduct, Product, UpdateProduct};

#[get("/products")]
pub async fn get_all_products(pool: web::Data<PgPool>) -> impl Responder {
    let result = sqlx::query_as::<_, Product>("SELECT * FROM products ORDER BY created_at DESC")
        .fetch_all(pool.get_ref())
        .await;

    match result {
        Ok(products) => HttpResponse::Ok().json(products),
        Err(e) => {
            log::error!("Failed to fetch products: {}", e);
            HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to fetch products"
            }))
        }
    }
}

#[get("/products/{id}")]
pub async fn get_product_by_id(pool: web::Data<PgPool>, id: web::Path<Uuid>) -> impl Responder {
    let result = sqlx::query_as::<_, Product>("SELECT * FROM products WHERE id = $1")
        .bind(id.into_inner())
        .fetch_optional(pool.get_ref())
        .await;

    match result {
        Ok(Some(product)) => HttpResponse::Ok().json(product),
        Ok(None) => HttpResponse::NotFound().json(serde_json::json!({
            "error": "Product not found"
        })),
        Err(e) => {
            log::error!("Database error: {}", e);
            HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to fetch product"
            }))
        }
    }
}

#[post("/products")]
pub async fn create_product(
    pool: web::Data<PgPool>,
    product: web::Json<CreateProduct>,
) -> impl Responder {
    if let Err(e) = product.validate() {
        return HttpResponse::BadRequest().json(serde_json::json!({
            "error": "Validation failed",
            "details": e.to_string()
        }));
    }

    let result = sqlx::query_as::<_, Product>(
        "INSERT INTO products (name, description, price, stock, category)
         VALUES ($1, $2, $3, $4, $5)
         RETURNING *",
    )
    .bind(&product.name)
    .bind(&product.description)
    .bind(product.price)
    .bind(product.stock)
    .bind(&product.category)
    .fetch_one(pool.get_ref())
    .await;

    match result {
        Ok(new_product) => HttpResponse::Created().json(new_product),
        Err(e) => {
            log::error!("Failed to create product: {}", e);
            HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to create product"
            }))
        }
    }
}

#[put("/products/{id}")]
pub async fn update_product(
    pool: web::Data<PgPool>,
    id: web::Path<Uuid>,
    product: web::Json<UpdateProduct>,
) -> impl Responder {
    if let Err(e) = product.validate() {
        return HttpResponse::BadRequest().json(serde_json::json!({
            "error": "Validation failed",
            "details": e.to_string()
        }));
    }

    let product_id = id.into_inner();

    let existing = sqlx::query_as::<_, Product>("SELECT * FROM products WHERE id = $1")
        .bind(product_id)
        .fetch_optional(pool.get_ref())
        .await;

    match existing {
        Ok(Some(existing_product)) => {
            let result = sqlx::query_as::<_, Product>(
                "UPDATE products
                 SET name = COALESCE($1, name),
                     description = COALESCE($2, description),
                     price = COALESCE($3, price),
                     stock = COALESCE($4, stock),
                     category = COALESCE($5, category),
                     updated_at = CURRENT_TIMESTAMP
                 WHERE id = $6
                 RETURNING *",
            )
            .bind(&product.name)
            .bind(&product.description)
            .bind(product.price)
            .bind(product.stock)
            .bind(&product.category)
            .bind(product_id)
            .fetch_one(pool.get_ref())
            .await;

            match result {
                Ok(updated_product) => HttpResponse::Ok().json(updated_product),
                Err(e) => {
                    log::error!("Failed to update product: {}", e);
                    HttpResponse::InternalServerError().json(serde_json::json!({
                        "error": "Failed to update product"
                    }))
                }
            }
        }
        Ok(None) => HttpResponse::NotFound().json(serde_json::json!({
            "error": "Product not found"
        })),
        Err(e) => {
            log::error!("Database error: {}", e);
            HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to fetch product"
            }))
        }
    }
}

#[delete("/products/{id}")]
pub async fn delete_product(pool: web::Data<PgPool>, id: web::Path<Uuid>) -> impl Responder {
    let result = sqlx::query("DELETE FROM products WHERE id = $1")
        .bind(id.into_inner())
        .execute(pool.get_ref())
        .await;

    match result {
        Ok(query_result) => {
            if query_result.rows_affected() > 0 {
                HttpResponse::NoContent().finish()
            } else {
                HttpResponse::NotFound().json(serde_json::json!({
                    "error": "Product not found"
                }))
            }
        }
        Err(e) => {
            log::error!("Failed to delete product: {}", e);
            HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to delete product"
            }))
        }
    }
}

#[get("/products/category/{category}")]
pub async fn get_products_by_category(
    pool: web::Data<PgPool>,
    category: web::Path<String>,
) -> impl Responder {
    let result = sqlx::query_as::<_, Product>(
        "SELECT * FROM products WHERE category = $1 ORDER BY created_at DESC",
    )
    .bind(category.into_inner())
    .fetch_all(pool.get_ref())
    .await;

    match result {
        Ok(products) => HttpResponse::Ok().json(products),
        Err(e) => {
            log::error!("Failed to fetch products by category: {}", e);
            HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to fetch products"
            }))
        }
    }
}
