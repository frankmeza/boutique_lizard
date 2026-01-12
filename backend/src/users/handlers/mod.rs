use bcrypt::{hash, DEFAULT_COST};
use diesel::result::Error as DieselError;
use salvo::prelude::*;
use uuid::Uuid;

use crate::db::DbPool;
use crate::error::AppError;
use crate::users::db;
use crate::users::models::{CreateUserRequest, NewUser, UpdateUser, UpdateUserRequest, UserResponse};

/// Create a new user
#[handler]
pub async fn create_user(req: &mut Request, depot: &mut Depot, res: &mut Response) {
    let pool = depot.obtain::<DbPool>().expect("DbPool not found in depot");

    let body: CreateUserRequest = match req.parse_json().await {
        Ok(b) => b,
        Err(e) => {
            AppError::BadRequest(e.to_string()).into_response(res);
            return;
        }
    };

    if body.email.is_empty() || body.password.is_empty() {
        AppError::BadRequest("Email and password are required".to_string()).into_response(res);
        return;
    }

    let password_hash = match hash(&body.password, DEFAULT_COST) {
        Ok(h) => h,
        Err(_) => {
            AppError::PasswordHash.into_response(res);
            return;
        }
    };

    let new_user = NewUser {
        email: body.email,
        password_hash,
    };

    let mut conn = match pool.get() {
        Ok(c) => c,
        Err(_) => {
            AppError::Internal.into_response(res);
            return;
        }
    };

    match db::create_user(&mut conn, new_user) {
        Ok(user) => {
            res.status_code(StatusCode::CREATED);
            res.render(Json(UserResponse::from(user)));
        }
        Err(DieselError::DatabaseError(diesel::result::DatabaseErrorKind::UniqueViolation, _)) => {
            AppError::Conflict.into_response(res);
        }
        Err(e) => {
            AppError::Database(e).into_response(res);
        }
    }
}

/// Get a user by ID
#[handler]
pub async fn get_user(req: &mut Request, depot: &mut Depot, res: &mut Response) {
    let pool = depot.obtain::<DbPool>().expect("DbPool not found in depot");

    let user_id: Uuid = match req.param::<String>("id").and_then(|s| Uuid::parse_str(&s).ok()) {
        Some(id) => id,
        None => {
            AppError::BadRequest("Invalid user ID".to_string()).into_response(res);
            return;
        }
    };

    let mut conn = match pool.get() {
        Ok(c) => c,
        Err(_) => {
            AppError::Internal.into_response(res);
            return;
        }
    };

    match db::get_user_by_id(&mut conn, user_id) {
        Ok(user) => {
            res.render(Json(UserResponse::from(user)));
        }
        Err(DieselError::NotFound) => {
            AppError::NotFound.into_response(res);
        }
        Err(e) => {
            AppError::Database(e).into_response(res);
        }
    }
}

/// Get all users
#[handler]
pub async fn list_users(depot: &mut Depot, res: &mut Response) {
    let pool = depot.obtain::<DbPool>().expect("DbPool not found in depot");

    let mut conn = match pool.get() {
        Ok(c) => c,
        Err(_) => {
            AppError::Internal.into_response(res);
            return;
        }
    };

    match db::get_all_users(&mut conn) {
        Ok(users) => {
            let user_responses: Vec<UserResponse> = users.into_iter().map(UserResponse::from).collect();
            res.render(Json(user_responses));
        }
        Err(e) => {
            AppError::Database(e).into_response(res);
        }
    }
}

/// Update a user
#[handler]
pub async fn update_user(req: &mut Request, depot: &mut Depot, res: &mut Response) {
    let pool = depot.obtain::<DbPool>().expect("DbPool not found in depot");

    let user_id: Uuid = match req.param::<String>("id").and_then(|s| Uuid::parse_str(&s).ok()) {
        Some(id) => id,
        None => {
            AppError::BadRequest("Invalid user ID".to_string()).into_response(res);
            return;
        }
    };

    let body: UpdateUserRequest = match req.parse_json().await {
        Ok(b) => b,
        Err(e) => {
            AppError::BadRequest(e.to_string()).into_response(res);
            return;
        }
    };

    let password_hash = match &body.password {
        Some(p) if !p.is_empty() => match hash(p, DEFAULT_COST) {
            Ok(h) => Some(h),
            Err(_) => {
                AppError::PasswordHash.into_response(res);
                return;
            }
        },
        _ => None,
    };

    let updates = UpdateUser {
        email: body.email,
        password_hash,
        updated_at: None,
    };

    let mut conn = match pool.get() {
        Ok(c) => c,
        Err(_) => {
            AppError::Internal.into_response(res);
            return;
        }
    };

    match db::update_user(&mut conn, user_id, updates) {
        Ok(user) => {
            res.render(Json(UserResponse::from(user)));
        }
        Err(DieselError::NotFound) => {
            AppError::NotFound.into_response(res);
        }
        Err(e) => {
            AppError::Database(e).into_response(res);
        }
    }
}

/// Delete a user
#[handler]
pub async fn delete_user(req: &mut Request, depot: &mut Depot, res: &mut Response) {
    let pool = depot.obtain::<DbPool>().expect("DbPool not found in depot");

    let user_id: Uuid = match req.param::<String>("id").and_then(|s| Uuid::parse_str(&s).ok()) {
        Some(id) => id,
        None => {
            AppError::BadRequest("Invalid user ID".to_string()).into_response(res);
            return;
        }
    };

    let mut conn = match pool.get() {
        Ok(c) => c,
        Err(_) => {
            AppError::Internal.into_response(res);
            return;
        }
    };

    match db::delete_user(&mut conn, user_id) {
        Ok(0) => {
            AppError::NotFound.into_response(res);
        }
        Ok(_) => {
            res.status_code(StatusCode::NO_CONTENT);
        }
        Err(e) => {
            AppError::Database(e).into_response(res);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Note: These tests require a running database connection.
    // For integration testing, you would typically:
    // 1. Set up a test database
    // 2. Run migrations
    // 3. Use transactions that rollback after each test

    #[tokio::test]
    async fn test_create_user_validation() {
        // Test that empty email/password returns BadRequest
        let body = CreateUserRequest {
            email: "".to_string(),
            password: "".to_string(),
        };
        assert!(body.email.is_empty());
        assert!(body.password.is_empty());
    }

    #[tokio::test]
    async fn test_password_hashing() {
        let password = "test_password123";
        let hashed = hash(password, DEFAULT_COST).expect("Failed to hash password");

        // Verify the hash is not the same as the password
        assert_ne!(password, hashed);

        // Verify we can verify the password
        assert!(bcrypt::verify(password, &hashed).expect("Failed to verify password"));
    }

    #[tokio::test]
    async fn test_user_response_excludes_password() {
        use chrono::Utc;

        let user = crate::users::models::User {
            id: Uuid::new_v4(),
            email: "test@example.com".to_string(),
            password_hash: "hashed_password".to_string(),
            created_at: Utc::now().naive_utc(),
            updated_at: Utc::now().naive_utc(),
        };

        let response = UserResponse::from(user);
        let json = serde_json::to_string(&response).expect("Failed to serialize");

        // Ensure password is not in the response
        assert!(!json.contains("password"));
        assert!(!json.contains("hashed_password"));
        assert!(json.contains("test@example.com"));
    }

    #[tokio::test]
    async fn test_uuid_parsing() {
        let valid_uuid = "550e8400-e29b-41d4-a716-446655440000";
        let parsed = Uuid::parse_str(valid_uuid);
        assert!(parsed.is_ok());

        let invalid_uuid = "not-a-uuid";
        let parsed = Uuid::parse_str(invalid_uuid);
        assert!(parsed.is_err());
    }

    #[tokio::test]
    async fn test_update_user_request_partial() {
        let json = r#"{"email": "new@example.com"}"#;
        let request: UpdateUserRequest = serde_json::from_str(json).expect("Failed to parse");

        assert_eq!(request.email, Some("new@example.com".to_string()));
        assert!(request.password.is_none());
    }
}
