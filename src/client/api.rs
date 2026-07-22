use iced_habits::models::{Habit, NewHabit, User};
use serde::{de::DeserializeOwned, Deserialize, Serialize};

#[derive(Clone)]
pub struct ApiClient {
    base_url: String,
}

#[derive(Debug, Serialize)]
struct AuthRequest {
    email: String,
    password: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AuthResponse {
    pub token: String,
    pub user: User,
}

#[derive(Debug, Deserialize)]
struct ErrorResponse {
    error: String,
}

#[derive(Debug, Clone)]
pub enum ApiError {
    Network(String),
    Auth(String),
    Server(String),
}

impl std::fmt::Display for ApiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ApiError::Network(msg) => write!(f, "Network error: {}", msg),
            ApiError::Auth(msg) => write!(f, "{}", msg),
            ApiError::Server(msg) => write!(f, "{}", msg),
        }
    }
}

// ============ Native (ureq) helpers ============

#[cfg(not(target_arch = "wasm32"))]
impl ApiClient {
    fn agent() -> ureq::Agent {
        ureq::Agent::config_builder()
            .http_status_as_error(false)
            .build()
            .into()
    }

    fn get_sync<R: DeserializeOwned>(&self, path: &str, token: Option<&str>) -> Result<R, ApiError> {
        let url = format!("{}{}", self.base_url, path);
        let mut req = Self::agent().get(&url);
        if let Some(t) = token {
            req = req.header("Authorization", &format!("Bearer {}", t));
        }

        let mut resp = req.call().map_err(|e| ApiError::Network(e.to_string()))?;
        let status = resp.status().as_u16();

        if (200..300).contains(&status) {
            resp.body_mut()
                .read_json::<R>()
                .map_err(|e| ApiError::Network(e.to_string()))
        } else if let Ok(err) = resp.body_mut().read_json::<ErrorResponse>() {
            if status == 401 {
                Err(ApiError::Auth(err.error))
            } else {
                Err(ApiError::Server(err.error))
            }
        } else {
            Err(ApiError::Server(format!("HTTP {}", status)))
        }
    }

    fn post_sync<B: Serialize, R: DeserializeOwned>(
        &self,
        path: &str,
        token: Option<&str>,
        body: &B,
    ) -> Result<R, ApiError> {
        let url = format!("{}{}", self.base_url, path);
        let mut req = Self::agent().post(&url);
        if let Some(t) = token {
            req = req.header("Authorization", &format!("Bearer {}", t));
        }

        let mut resp = req.send_json(body).map_err(|e| ApiError::Network(e.to_string()))?;
        let status = resp.status().as_u16();

        if (200..300).contains(&status) {
            resp.body_mut()
                .read_json::<R>()
                .map_err(|e| ApiError::Network(e.to_string()))
        } else if let Ok(err) = resp.body_mut().read_json::<ErrorResponse>() {
            if status == 401 {
                Err(ApiError::Auth(err.error))
            } else {
                Err(ApiError::Server(err.error))
            }
        } else {
            Err(ApiError::Server(format!("HTTP {}", status)))
        }
    }
}

// ============ WASM (reqwest) helpers ============

#[cfg(target_arch = "wasm32")]
impl ApiClient {
    async fn get_async<R: DeserializeOwned>(&self, path: &str, token: Option<&str>) -> Result<R, ApiError> {
        let url = format!("{}{}", self.base_url, path);
        let client = reqwest::Client::new();
        let mut req = client.get(&url);
        if let Some(t) = token {
            req = req.bearer_auth(t);
        }

        let resp = req.send().await.map_err(|e| ApiError::Network(e.to_string()))?;

        if resp.status().is_success() {
            resp.json::<R>().await.map_err(|e| ApiError::Network(e.to_string()))
        } else {
            let status = resp.status().as_u16();
            let err = resp.json::<ErrorResponse>().await.map_err(|e| ApiError::Network(e.to_string()))?;
            if status == 401 {
                Err(ApiError::Auth(err.error))
            } else {
                Err(ApiError::Server(err.error))
            }
        }
    }

    async fn post_async<B: Serialize, R: DeserializeOwned>(
        &self,
        path: &str,
        token: Option<&str>,
        body: &B,
    ) -> Result<R, ApiError> {
        let url = format!("{}{}", self.base_url, path);
        let client = reqwest::Client::new();
        let mut req = client.post(&url);
        if let Some(t) = token {
            req = req.bearer_auth(t);
        }

        let resp = req.json(body).send().await.map_err(|e| ApiError::Network(e.to_string()))?;

        if resp.status().is_success() {
            resp.json::<R>().await.map_err(|e| ApiError::Network(e.to_string()))
        } else {
            let status = resp.status().as_u16();
            let err = resp.json::<ErrorResponse>().await.map_err(|e| ApiError::Network(e.to_string()))?;
            if status == 401 {
                Err(ApiError::Auth(err.error))
            } else {
                Err(ApiError::Server(err.error))
            }
        }
    }
}

// ============ Public API ============

impl ApiClient {
    pub fn new(base_url: &str) -> Self {
        Self {
            base_url: base_url.to_string(),
        }
    }

    pub async fn login(&self, email: String, password: String) -> Result<AuthResponse, ApiError> {
        let body = AuthRequest { email, password };
        #[cfg(not(target_arch = "wasm32"))]
        { self.post_sync("/api/login", None, &body) }
        #[cfg(target_arch = "wasm32")]
        { self.post_async("/api/login", None, &body).await }
    }

    pub async fn signup(&self, email: String, password: String) -> Result<AuthResponse, ApiError> {
        let body = AuthRequest { email, password };
        #[cfg(not(target_arch = "wasm32"))]
        { self.post_sync("/api/signup", None, &body) }
        #[cfg(target_arch = "wasm32")]
        { self.post_async("/api/signup", None, &body).await }
    }

    pub async fn list_habits(&self, token: &str) -> Result<Vec<Habit>, ApiError> {
        #[cfg(not(target_arch = "wasm32"))]
        { self.get_sync("/api/habits", Some(token)) }
        #[cfg(target_arch = "wasm32")]
        { self.get_async("/api/habits", Some(token)).await }
    }

    pub async fn create_habit(&self, token: &str, habit: NewHabit) -> Result<Habit, ApiError> {
        #[cfg(not(target_arch = "wasm32"))]
        { self.post_sync("/api/habits", Some(token), &habit) }
        #[cfg(target_arch = "wasm32")]
        { self.post_async("/api/habits", Some(token), &habit).await }
    }

    pub async fn complete_habit(&self, token: &str, habit_id: i64) -> Result<Habit, ApiError> {
        let path = format!("/api/habits/{}/complete", habit_id);
        #[cfg(not(target_arch = "wasm32"))]
        { self.post_sync(&path, Some(token), &()) }
        #[cfg(target_arch = "wasm32")]
        { self.post_async(&path, Some(token), &()).await }
    }
}
