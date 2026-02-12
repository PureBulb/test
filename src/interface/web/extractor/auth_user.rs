use axum::{
    extract::FromRequestParts,
    http::request::Parts,
    response::{IntoResponse, Response},
    http::StatusCode,
    Json,
};
use jsonwebtoken::{decode, DecodingKey, Validation};
use log::debug;
use serde::{Deserialize, Serialize};
use crate::infrastructure::{utils::dyn_generator::{DYN_GENERATOR, }};
use crate::application::vo::response_vo::Response as MyResponse;
use crate::application::exception::errorcode::ErrCode;
#[derive(Debug, Deserialize, Serialize)]
pub struct AuthUser {
    #[serde(rename = "sub")]
    pub id: i64,
    pub username: String,
    pub exp: usize,
    pub iat: usize,
    pub iss: String,
}

#[derive(Debug)]
pub enum AuthError {
    InvalidToken,
    MissingToken,
    InvalidHeader,
}

impl IntoResponse for AuthError {
    fn into_response(self) -> Response {
        let (status, error_message) = match self {
            AuthError::InvalidToken => (StatusCode::UNAUTHORIZED, "Invalid token"),
            AuthError::MissingToken => (StatusCode::UNAUTHORIZED, "Missing token"),
            AuthError::InvalidHeader => (StatusCode::BAD_REQUEST, "Invalid header"),
        };
        
        (status, Json(
            MyResponse::<()>{
                code:ErrCode::InvalidUser.code(),
                message:ErrCode::InvalidUser.message().to_string(),
                data:None
            }
        )).into_response()
    }
}

impl<S> FromRequestParts<S> for AuthUser
where
    S: Send + Sync,
{
    type Rejection = AuthError;

    async fn from_request_parts(
        parts: &mut Parts,
        _state: &S,
    ) -> Result<Self, Self::Rejection> {
        let auth_header = parts
            .headers
            .get("Authorization")
            .and_then(|v| v.to_str().ok())
            .ok_or(AuthError::MissingToken)?;

        let token = if auth_header.starts_with("Bearer ") {
            &auth_header[7..]
        } else {
            return Err(AuthError::InvalidHeader);
        };
        let secret = DYN_GENERATOR.lock().unwrap().get_dyn_token();
        let old_secret = DYN_GENERATOR.lock().unwrap().get_dyn_old_token();
        let claims = match decode::<AuthUser>(
            token,
            &DecodingKey::from_secret(secret.as_ref()),
            &Validation::default(),
        ) {
            Ok(data) => data.claims,
            Err(e) => {
                debug!("使用当前 secret 验证失败: {},secret:{}", e,secret);
    
                // 如果存在 old_secret，再试一次
                if let Some(old) = old_secret {
                    match decode::<AuthUser>(
                        token,
                        &DecodingKey::from_secret(old.as_ref()),
                        &Validation::default(),
                    ) {
                        Ok(data) => data.claims,
                        Err(e) => {
                            debug!("使用 old_secret 验证失败: {},token:{}", e,old);
                            return Err(AuthError::InvalidToken);
                        }
                    }
                } else {
                    debug!("old_secret已过期: {}", e);
                    return Err(AuthError::InvalidToken);
                }
            }
        };

        Ok(claims)
    }
}