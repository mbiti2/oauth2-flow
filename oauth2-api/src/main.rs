

use axum::{
    extract::{Query, State},
    http::{self, HeaderMap, StatusCode, Uri},
    response::{Json, Redirect},
    routing::{get, post},
    Router,
};
use serde::{Deserialize, Serialize};
use sqlx::{PgPool, postgres::PgPoolOptions};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use url::Origin;
use tracing::{info, warn};
use url::Url;
use chrono::{DateTime, Utc};
use uuid::Uuid;
use bcrypt::{hash, verify, DEFAULT_COST};
use tower_http::cors::{CorsLayer, Any};

#[derive(Debug, Clone)]
struct AppState {
    oauth_config: OAuthConfig,
    db_pool: PgPool,
}

#[derive(Debug, Clone)]
struct OAuthConfig {
    client_id: String,
    client_secret: String,
    redirect_uri: String,
    authorization_endpoint: String,
    token_endpoint: String,
    userinfo_endpoint: String,
}

#[derive(Debug, Deserialize)]
struct AuthCodeResponse {
    code: String,
    state: String,
}

#[derive(Debug, Deserialize)]
struct TokenResponse {
    access_token: String,
    token_type: String,
    expires_in: Option<u64>,
    refresh_token: Option<String>,
    scope: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
struct UserInfo {
    sub: String,
    name: Option<String>,
    email: Option<String>,
    email_verified: Option<bool>,
    preferred_username: Option<String>,
}

#[derive(Debug, Serialize)]
struct ErrorResponse {
    error: String,
    description: Option<String>,
}

#[derive(Debug, Serialize)]
struct LoginResponse {
    auth_url: String,
    state: String,
}

#[derive(Debug, Serialize)]
struct CallbackResponse {
    message: String,
    access_token: String,
}

#[derive(Debug, Serialize)]
struct LogoutResponse {
    message: String,
}

// User management structures
#[derive(Debug, Deserialize)]
struct RegisterRequest {
    first_name: String,
    last_name: String,
    email: String,
    password: String,
}

#[derive(Debug, Deserialize)]
struct LoginRequest {
    email: String,
    password: String,
}

#[derive(Debug, Serialize)]
struct AuthResponse {
    message: String,
    user: UserInfo,
    token: String,
}

// Database models
#[derive(Debug, sqlx::FromRow)]
struct OAuthState {
    id: Uuid,
    state_param: String,
    status: String,
    created_at: DateTime<Utc>,
    expires_at: DateTime<Utc>,
}

#[derive(Debug, sqlx::FromRow)]
struct OAuthToken {
    id: Uuid,
    state_param: String,
    access_token: String,
    token_type: String,
    expires_in: Option<i64>,
    scope: Option<String>,
    created_at: DateTime<Utc>,
}

#[derive(Debug, sqlx::FromRow)]
struct User {
    id: Uuid,
    first_name: String,
    last_name: String,
    email: String,
    password_hash: String,
    email_verified: bool,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize tracing
    tracing_subscriber::fmt::init();

    // Database connection
    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgresql://mbiti:password@localhost:5432/oauth-demo".to_string());
    
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await?;

    // Create tables if they don't exist
    create_tables(&pool).await?;

    let oauth_config = OAuthConfig {
        client_id: "rust".to_string(),
        client_secret: "JLTztLz0Q3j7rzObhUUuj2L2lFfJXkHB".to_string(),
        redirect_uri: "http://localhost:5173/callback".to_string(),
        authorization_endpoint: "http://localhost:7000/realms/rust-client/protocol/openid-connect/auth".to_string(),
        token_endpoint: "http://localhost:7000/realms/rust-client/protocol/openid-connect/token".to_string(),
        userinfo_endpoint: "http://localhost:7000/realms/rust-client/protocol/openid-connect/userinfo".to_string(),
    };

    let state = AppState {
        oauth_config,
        db_pool: pool,
    };

    // Configure CORS
    let cors = CorsLayer::new()
        .allow_origin("http://localhost:5173".parse::<http::HeaderValue>().unwrap())
        .allow_methods([
            http::Method::GET,
            http::Method::POST,
            http::Method::PUT,
            http::Method::DELETE,
            http::Method::OPTIONS,
        ])
        .allow_headers([
            http::header::AUTHORIZATION,
            http::header::CONTENT_TYPE,
            http::header::ACCEPT,
            http::header::ORIGIN,
        ])
        .allow_credentials(true);

    let app = Router::new()
        .route("/api/health", get(health))
        .route("/api/login", get(login))
        .route("/api/callback", get(callback))
        .route("/api/userinfo", get(userinfo))
        .route("/api/logout", get(logout))
        .route("/api/auth/register", post(register))
        .route("/api/auth/login", post(auth_login))
        .layer(cors)
        .with_state(state);

    info!("Starting OAuth2 API server on http://localhost:3000");
    
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
    
    Ok(())
}

async fn create_tables(pool: &PgPool) -> Result<(), sqlx::Error> {
    // Create oauth_states table
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS oauth_states (
            id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
            state_param VARCHAR(255) NOT NULL UNIQUE,
            status VARCHAR(50) NOT NULL DEFAULT 'pending',
            created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
            expires_at TIMESTAMP WITH TIME ZONE DEFAULT (NOW() + INTERVAL '10 minutes')
        )
        "#
    )
    .execute(pool)
    .await?;

    // Create oauth_tokens table
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS oauth_tokens (
            id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
            state_param VARCHAR(255) NOT NULL UNIQUE,
            access_token TEXT NOT NULL,
            token_type VARCHAR(50) NOT NULL,
            expires_in INTEGER,
            scope VARCHAR(255),
            created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
        )
        "#
    )
    .execute(pool)
    .await?;

    // Create users table
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS users (
            id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
            first_name VARCHAR(100) NOT NULL,
            last_name VARCHAR(100) NOT NULL,
            email VARCHAR(255) NOT NULL UNIQUE,
            password_hash VARCHAR(255) NOT NULL,
            email_verified BOOLEAN DEFAULT FALSE,
            created_at TIMESTAMP WITH TIME ZONE DEFAULT NOW(),
            updated_at TIMESTAMP WITH TIME ZONE DEFAULT NOW()
        )
        "#
    )
    .execute(pool)
    .await?;

    info!("Database tables created successfully");
    Ok(())
}

async fn health() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "status": "ok",
        "message": "OAuth2 API server is running"
    }))
}

async fn login(State(state): State<AppState>) -> Result<Json<LoginResponse>, (StatusCode, Json<ErrorResponse>)> {
    let state_param = uuid::Uuid::new_v4().to_string();
    
    // Store the state parameter in database
    let result = sqlx::query(
        "INSERT INTO oauth_states (state_param, status) VALUES ($1, $2)"
    )
    .bind(&state_param)
    .bind("pending")
    .execute(&state.db_pool)
    .await;

    if let Err(e) = result {
        warn!("Failed to store state parameter: {}", e);
        return Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorResponse {
                error: "Failed to store state parameter".to_string(),
                description: Some(e.to_string()),
            }),
        ));
    }

    let mut auth_url = Url::parse(&state.oauth_config.authorization_endpoint).unwrap();
    auth_url.query_pairs_mut().extend_pairs(&[
        ("response_type", "code"),
        ("client_id", &state.oauth_config.client_id),
        ("redirect_uri", &state.oauth_config.redirect_uri),
        ("state", &state_param),
        ("scope", "openid profile email"),
    ]);

    info!("Generated authorization URL: {}", auth_url);
    
    Ok(Json(LoginResponse {
        auth_url: auth_url.to_string(),
        state: state_param,
    }))
}

async fn register(
    State(state): State<AppState>,
    Json(payload): Json<RegisterRequest>,
) -> Result<Json<AuthResponse>, (StatusCode, Json<ErrorResponse>)> {
    // Validate input
    if payload.first_name.trim().is_empty() || payload.last_name.trim().is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(ErrorResponse {
                error: "First name and last name are required".to_string(),
                description: None,
            }),
        ));
    }

    if payload.password.len() < 6 {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(ErrorResponse {
                error: "Password must be at least 6 characters".to_string(),
                description: None,
            }),
        ));
    }

    // Check if user already exists
    let existing_user = sqlx::query_as::<_, User>(
        "SELECT * FROM users WHERE email = $1"
    )
    .bind(&payload.email)
    .fetch_optional(&state.db_pool)
    .await
    .map_err(|e| {
        warn!("Database error: {}", e);
        (StatusCode::INTERNAL_SERVER_ERROR, Json(ErrorResponse {
            error: "Database error".to_string(),
            description: Some(e.to_string()),
        }))
    })?;

    if existing_user.is_some() {
        return Err((
            StatusCode::CONFLICT,
            Json(ErrorResponse {
                error: "User with this email already exists".to_string(),
                description: None,
            }),
        ));
    }

    // Hash password
    let password_hash = hash(payload.password.as_bytes(), DEFAULT_COST)
        .map_err(|e| {
            warn!("Password hashing error: {}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, Json(ErrorResponse {
                error: "Password hashing failed".to_string(),
                description: Some(e.to_string()),
            }))
        })?;

    // Create user
    let user_id = Uuid::new_v4();
    let result = sqlx::query(
        "INSERT INTO users (id, first_name, last_name, email, password_hash) VALUES ($1, $2, $3, $4, $5)"
    )
    .bind(user_id)
    .bind(&payload.first_name)
    .bind(&payload.last_name)
    .bind(&payload.email)
    .bind(&password_hash)
    .execute(&state.db_pool)
    .await;

    if let Err(e) = result {
        warn!("Failed to create user: {}", e);
        return Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorResponse {
                error: "Failed to create user".to_string(),
                description: Some(e.to_string()),
            }),
        ));
    }

    // Generate a simple token (in production, use JWT)
    let token = format!("user_token_{}", user_id);

    let email = payload.email.clone();
    let user_info = UserInfo {
        sub: user_id.to_string(),
        name: Some(format!("{} {}", payload.first_name, payload.last_name)),
        email: Some(payload.email),
        email_verified: Some(false),
        preferred_username: Some(payload.first_name.to_lowercase()),
    };

    info!("User registered successfully: {}", email);
    
    Ok(Json(AuthResponse {
        message: "User registered successfully".to_string(),
        user: user_info,
        token,
    }))
}

async fn auth_login(
    State(state): State<AppState>,
    Json(payload): Json<LoginRequest>,
) -> Result<Json<AuthResponse>, (StatusCode, Json<ErrorResponse>)> {
    // Find user by email
    let user = sqlx::query_as::<_, User>(
        "SELECT * FROM users WHERE email = $1"
    )
    .bind(&payload.email)
    .fetch_optional(&state.db_pool)
    .await
    .map_err(|e| {
        warn!("Database error: {}", e);
        (StatusCode::INTERNAL_SERVER_ERROR, Json(ErrorResponse {
            error: "Database error".to_string(),
            description: Some(e.to_string()),
        }))
    })?;

    if user.is_none() {
        return Err((
            StatusCode::UNAUTHORIZED,
            Json(ErrorResponse {
                error: "Invalid email or password".to_string(),
                description: None,
            }),
        ));
    }

    let user = user.unwrap();

    // Verify password
    let is_valid = verify(payload.password.as_bytes(), &user.password_hash)
        .map_err(|e| {
            warn!("Password verification error: {}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, Json(ErrorResponse {
                error: "Password verification failed".to_string(),
                description: Some(e.to_string()),
            }))
        })?;

    if !is_valid {
        return Err((
            StatusCode::UNAUTHORIZED,
            Json(ErrorResponse {
                error: "Invalid email or password".to_string(),
                description: None,
            }),
        ));
    }

    // Generate a simple token (in production, use JWT)
    let token = format!("user_token_{}", user.id);

    let user_info = UserInfo {
        sub: user.id.to_string(),
        name: Some(format!("{} {}", user.first_name, user.last_name)),
        email: Some(user.email),
        email_verified: Some(user.email_verified),
        preferred_username: Some(user.first_name.to_lowercase()),
    };

    info!("User logged in successfully: {}", payload.email);
    
    Ok(Json(AuthResponse {
        message: "Login successful".to_string(),
        user: user_info,
        token,
    }))
}

async fn callback(
    State(state): State<AppState>,
    Query(params): Query<AuthCodeResponse>,
) -> Result<Json<CallbackResponse>, (StatusCode, Json<ErrorResponse>)> {
    info!("Received callback with code: {} and state: {}", params.code, params.state);

    // Verify state parameter exists in database
    let state_record = sqlx::query_as::<_, OAuthState>(
        "SELECT * FROM oauth_states WHERE state_param = $1 AND status = 'pending' AND expires_at > NOW()"
    )
    .bind(&params.state)
    .fetch_optional(&state.db_pool)
    .await
    .map_err(|e| {
        warn!("Database error: {}", e);
        (StatusCode::INTERNAL_SERVER_ERROR, Json(ErrorResponse {
            error: "Database error".to_string(),
            description: Some(e.to_string()),
        }))
    })?;

    if state_record.is_none() {
        warn!("Invalid or expired state parameter: {}", params.state);
        return Err((
            StatusCode::BAD_REQUEST,
            Json(ErrorResponse {
                error: "Invalid or expired state parameter".to_string(),
                description: None,
            }),
        ));
    }

    // Exchange authorization code for access token
    let token_response = exchange_code_for_token(&state.oauth_config, &params.code).await
        .map_err(|e| {
            warn!("Token exchange failed: {}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, Json(ErrorResponse {
                error: "Token exchange failed".to_string(),
                description: Some(e.to_string()),
            }))
        })?;

    // Store the access token in database
    let token_result = sqlx::query(
        "INSERT INTO oauth_tokens (state_param, access_token, token_type, expires_in, scope) VALUES ($1, $2, $3, $4, $5)"
    )
    .bind(&params.state)
    .bind(&token_response.access_token)
    .bind(&token_response.token_type)
    .bind(token_response.expires_in.map(|e| e as i64))
    .bind(&token_response.scope)
    .execute(&state.db_pool)
    .await;

    if let Err(e) = token_result {
        warn!("Failed to store access token: {}", e);
        return Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorResponse {
                error: "Failed to store access token".to_string(),
                description: Some(e.to_string()),
            }),
        ));
    }

    // Update state status to completed
    let _ = sqlx::query(
        "UPDATE oauth_states SET status = 'completed' WHERE state_param = $1"
    )
    .bind(&params.state)
    .execute(&state.db_pool)
    .await;

    Ok(Json(CallbackResponse {
        message: "Authentication successful".to_string(),
        access_token: token_response.access_token,
    }))
}

async fn userinfo(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<UserInfo>, (StatusCode, Json<ErrorResponse>)> {
    // Get access token from Authorization header
    let auth_header = headers.get("authorization")
        .and_then(|h| h.to_str().ok())
        .and_then(|h| h.strip_prefix("Bearer "));

    let access_token = if let Some(token) = auth_header {
        token
    } else {
        return Err((
            StatusCode::UNAUTHORIZED,
            Json(ErrorResponse {
                error: "Missing or invalid Authorization header".to_string(),
                description: None,
            }),
        ));
    };

    let user_info = get_user_info(&state.oauth_config, access_token).await
        .map_err(|e| {
            warn!("Failed to get user info: {}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, Json(ErrorResponse {
                error: "Failed to get user info".to_string(),
                description: Some(e.to_string()),
            }))
        })?;

    Ok(Json(user_info))
}

async fn logout() -> Json<LogoutResponse> {
    // In a real app, you'd clear the session and redirect to Keycloak logout
    Json(LogoutResponse {
        message: "Logged out successfully".to_string(),
    })
}

async fn exchange_code_for_token(
    config: &OAuthConfig,
    code: &str,
) -> Result<TokenResponse, anyhow::Error> {
    let client = reqwest::Client::new();
    
    let mut params = HashMap::new();
    params.insert("grant_type", "authorization_code");
    params.insert("client_id", &config.client_id);
    params.insert("client_secret", &config.client_secret);
    params.insert("code", code);
    params.insert("redirect_uri", &config.redirect_uri);

    let response = client
        .post(&config.token_endpoint)
        .form(&params)
        .send()
        .await?;

    if !response.status().is_success() {
        let error_text = response.text().await?;
        warn!("Token endpoint error: {}", error_text);
        return Err(anyhow::anyhow!("Token endpoint returned error: {}", error_text));
    }

    let token_response: TokenResponse = response.json().await?;
    info!("Successfully exchanged code for token");
    Ok(token_response)
}

async fn get_user_info(
    config: &OAuthConfig,
    access_token: &str,
) -> Result<UserInfo, anyhow::Error> {
    let client = reqwest::Client::new();
    
    let response = client
        .get(&config.userinfo_endpoint)
        .header("Authorization", format!("Bearer {}", access_token))
        .send()
        .await?;

    if !response.status().is_success() {
        let error_text = response.text().await?;
        warn!("Userinfo endpoint error: {}", error_text);
        return Err(anyhow::anyhow!("Userinfo endpoint returned error: {}", error_text));
    }

    let user_info: UserInfo = response.json().await?;
    info!("Successfully retrieved user info for user: {}", user_info.sub);
    Ok(user_info)
}
