use crate::auth::{AuthUser, create_token, hash_password, verify_password};
use crate::database::HabitDb;
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use iced_habits::models::{Habit, NewHabit, User};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct SignupRequest {
    pub email: String,
    pub password: String,
}

#[derive(Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Serialize)]
pub struct AuthResponse {
    pub token: String,
    pub user: User,
}

#[derive(Serialize)]
pub struct ErrorResponse {
    pub error: String,
}

pub async fn signup(
    State(db): State<HabitDb>,
    Json(req): Json<SignupRequest>,
) -> Result<Json<AuthResponse>, (StatusCode, Json<ErrorResponse>)> {
    if let Ok(Some(_)) = db.get_user_by_email(&req.email).await {
        return Err((
            StatusCode::CONFLICT,
            Json(ErrorResponse {
                error: "Email already registered".to_string(),
            }),
        ));
    }

    let password_hash = hash_password(&req.password).map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorResponse {
                error: "Failed to hash password".to_string(),
            }),
        )
    })?;

    let user_row = db
        .create_user(&req.email, &password_hash)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse {
                    error: format!("Failed to create user: {}", e),
                }),
            )
        })?;

    let user: User = user_row.into();

    let token = create_token(user.id).map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorResponse {
                error: "Failed to create token".to_string(),
            }),
        )
    })?;

    Ok(Json(AuthResponse { token, user }))
}

pub async fn login(
    State(db): State<HabitDb>,
    Json(req): Json<LoginRequest>,
) -> Result<Json<AuthResponse>, (StatusCode, Json<ErrorResponse>)> {
    // Find user
    let user_row = db
        .get_user_by_email(&req.email)
        .await
        .map_err(|_| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse {
                    error: "Database error".to_string(),
                }),
            )
        })?
        .ok_or_else(|| {
            (
                StatusCode::UNAUTHORIZED,
                Json(ErrorResponse {
                    error: "Invalid credentials".to_string(),
                }),
            )
        })?;

    // Verify password
    if !verify_password(&req.password, &user_row.password_hash) {
        return Err((
            StatusCode::UNAUTHORIZED,
            Json(ErrorResponse {
                error: "Invalid credentials".to_string(),
            }),
        ));
    }

    let user: User = user_row.into();

    // Create token
    let token = create_token(user.id).map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorResponse {
                error: "Failed to create token".to_string(),
            }),
        )
    })?;

    Ok(Json(AuthResponse { token, user }))
}

// ============ Habit Handlers ============

pub async fn list_habits(
    State(db): State<HabitDb>,
    AuthUser(user_id): AuthUser,
) -> Result<Json<Vec<Habit>>, (StatusCode, Json<ErrorResponse>)> {
    let habits = db.list_habits(user_id).await.map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorResponse {
                error: format!("Failed to fetch habits: {}", e),
            }),
        )
    })?;

    Ok(Json(habits))
}

pub async fn create_habit(
    State(db): State<HabitDb>,
    AuthUser(user_id): AuthUser,
    Json(new_habit): Json<NewHabit>,
) -> Result<(StatusCode, Json<Habit>), (StatusCode, Json<ErrorResponse>)> {
    let habit = db.create_habit(user_id, new_habit).await.map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorResponse {
                error: format!("Failed to create habit: {}", e),
            }),
        )
    })?;

    Ok((StatusCode::CREATED, Json(habit)))
}

pub async fn complete_habit(
    State(db): State<HabitDb>,
    AuthUser(user_id): AuthUser,
    Path(habit_id): Path<i64>,
) -> Result<Json<Habit>, (StatusCode, Json<ErrorResponse>)> {
    // Add completion
    db.add_completion(habit_id, user_id).await.map_err(|e| {
        (
            StatusCode::NOT_FOUND,
            Json(ErrorResponse {
                error: format!("Habit not found or not owned by user: {}", e),
            }),
        )
    })?;

    // Fetch updated habit
    let habit = db
        .get_habit(habit_id, user_id)
        .await
        .map_err(|e| {
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse {
                    error: format!("Failed to fetch habit: {}", e),
                }),
            )
        })?
        .ok_or_else(|| {
            (
                StatusCode::NOT_FOUND,
                Json(ErrorResponse {
                    error: "Habit not found".to_string(),
                }),
            )
        })?;

    Ok(Json(habit))
}

pub async fn delete_habit(
    State(db): State<HabitDb>,
    AuthUser(user_id): AuthUser,
    Path(habit_id): Path<i64>,
) -> Result<StatusCode, (StatusCode, Json<ErrorResponse>)> {
    let deleted = db.delete_habit(habit_id, user_id).await.map_err(|e| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorResponse {
                error: format!("Failed to delete habit: {}", e),
            }),
        )
    })?;

    if deleted {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err((
            StatusCode::NOT_FOUND,
            Json(ErrorResponse {
                error: "Habit not found".to_string(),
            }),
        ))
    }
}

pub async fn health() -> &'static str {
    "OK"
}
