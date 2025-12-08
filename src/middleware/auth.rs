use actix_web::{
    dev::{forward_ready, Service, ServiceRequest, ServiceResponse, Transform},
    Error, HttpMessage, HttpResponse,
};
use futures::future::LocalBoxFuture;
use std::future::{ready, Ready};

use crate::models::Claims;
use crate::utils::JwtUtils;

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

pub struct JwtAuthMiddleware<S> {
    service: S,
}

impl<S, B> Service<ServiceRequest> for JwtAuthMiddleware<S>
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error>,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type Future = LocalBoxFuture<'static, Result<Self::Response, Self::Error>>;

    forward_ready!(service);

    fn call(&self, req: ServiceRequest) -> Self::Future {
        let auth_header = req.headers().get("Authorization");

        let token = match auth_header {
            Some(header_value) => {
                let auth_str = header_value.to_str().unwrap_or("");
                if auth_str.starts_with("Bearer ") {
                    Some(auth_str[7..].to_string())
                } else {
                    None
                }
            }
            None => None,
        };

        if let Some(token) = token {
            match JwtUtils::verify_token(&token) {
                Ok(claims) => {
                    req.extensions_mut().insert(claims);
                    let fut = self.service.call(req);
                    Box::pin(async move {
                        let res = fut.await?;
                        Ok(res)
                    })
                }
                Err(_) => {
                    Box::pin(async move {
                        Err(actix_web::error::ErrorUnauthorized("Invalid token"))
                    })
                }
            }
        } else {
            Box::pin(async move {
                Err(actix_web::error::ErrorUnauthorized("Missing authorization header"))
            })
        }
    }
}

// Session-based authentication middleware
use crate::utils::SessionUtils;
use actix_web::web::Data;
use sqlx::PgPool;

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

pub struct SessionAuthMiddleware<S> {
    service: S,
}

impl<S, B> Service<ServiceRequest> for SessionAuthMiddleware<S>
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error>,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type Future = LocalBoxFuture<'static, Result<Self::Response, Self::Error>>;

    forward_ready!(service);

    fn call(&self, req: ServiceRequest) -> Self::Future {
        let session_token = req
            .cookie("session_token")
            .map(|cookie| cookie.value().to_string());

        if let Some(token) = session_token {
            let pool = req.app_data::<Data<PgPool>>().cloned();

            if let Some(pool) = pool {
                let fut = self.service.call(req);
                Box::pin(async move {
                    match SessionUtils::validate_session(&pool, &token).await {
                        Ok(Some(session)) => {
                            // Session is valid, could insert session data into request extensions
                            let res = fut.await?;
                            Ok(res)
                        }
                        Ok(None) => {
                            Err(actix_web::error::ErrorUnauthorized("Invalid or expired session"))
                        }
                        Err(_) => {
                            Err(actix_web::error::ErrorInternalServerError("Session validation failed"))
                        }
                    }
                })
            } else {
                Box::pin(async move {
                    Err(actix_web::error::ErrorInternalServerError("Database pool not available"))
                })
            }
        } else {
            Box::pin(async move {
                Err(actix_web::error::ErrorUnauthorized("Missing session token"))
            })
        }
    }
}

// Helper extractor for getting authenticated user claims
use actix_web::{FromRequest, HttpRequest};
use std::pin::Pin;

pub struct AuthenticatedUser(pub Claims);

impl FromRequest for AuthenticatedUser {
    type Error = Error;
    type Future = Pin<Box<dyn std::future::Future<Output = Result<Self, Self::Error>>>>;

    fn from_request(req: &HttpRequest, _: &mut actix_web::dev::Payload) -> Self::Future {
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
