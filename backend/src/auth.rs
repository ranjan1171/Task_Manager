use argon2::{Argon2, PasswordHasher, PasswordVerifier};
use axum::http::{header, HeaderMap};
use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use password_hash::{rand_core::OsRng, PasswordHash, SaltString};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::error::AppError;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Claims {
    pub sub: String,
    pub email: String,
    pub role: String,
    pub exp: usize,
}

pub fn hash_value(value: &str) -> String {
    let digest = Sha256::digest(value.as_bytes());
    hex::encode(digest)
}

pub fn hash_password(password: &str) -> Result<String, AppError> {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map(|hash| hash.to_string())
        .map_err(|e| AppError::internal(format!("Failed to hash password: {e}")))
}

pub fn verify_password(password: &str, stored: &str) -> bool {
    PasswordHash::new(stored)
        .ok()
        .map(|parsed| {
            Argon2::default()
                .verify_password(password.as_bytes(), &parsed)
                .is_ok()
        })
        .unwrap_or(false)
}

pub fn create_jwt(user_id: &str, email: &str, role: &str, secret: &str) -> Result<String, AppError> {
    let exp = (Utc::now() + Duration::hours(8)).timestamp() as usize;
    let claims = Claims {
        sub: user_id.to_string(),
        email: email.to_string(),
        role: role.to_string(),
        exp,
    };
    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .map_err(|e| AppError::internal(format!("Failed to encode JWT: {e}")))
}

pub fn authenticate(headers: &HeaderMap, secret: &str) -> Result<Claims, AppError> {
    let value = headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| AppError::unauthorized("Missing Authorization header"))?;
    let token = value
        .strip_prefix("Bearer ")
        .ok_or_else(|| AppError::unauthorized("Expected Bearer token"))?;
    decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &Validation::default(),
    )
    .map(|data| data.claims)
    .map_err(|_| AppError::unauthorized("Invalid or expired token"))
}

pub fn require_admin(claims: &Claims) -> Result<(), AppError> {
    if claims.role != "admin" {
        return Err(AppError::forbidden("Only admins can perform this action"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::HeaderValue;

    #[test]
    fn password_hashing_verifies_and_rejects_mismatch() {
        let hashed = hash_password("Password123!").expect("password hash");
        assert_ne!(hashed, "Password123!");
        assert!(verify_password("Password123!", &hashed));
        assert!(!verify_password("WrongPassword", &hashed));
    }

    #[test]
    fn otp_hash_is_not_plaintext_and_matches_deterministically() {
        let code = "482910";
        let hashed = hash_value(code);
        assert_ne!(hashed, code);
        assert_eq!(hashed.len(), 64);
        assert_eq!(hashed, hash_value("482910"));
        assert_ne!(hashed, hash_value("000000"));
    }

    #[test]
    fn jwt_roundtrip_and_invalid_secret_rejection() {
        let token = create_jwt("user-1", "jamesbond@example.com", "staff", "super-secret")
            .expect("jwt creation");

        let mut headers = HeaderMap::new();
        headers.insert(
            header::AUTHORIZATION,
            HeaderValue::from_str(&format!("Bearer {token}")).expect("header value"),
        );

        let claims = authenticate(&headers, "super-secret").expect("valid token");
        assert_eq!(claims.sub, "user-1");
        assert_eq!(claims.email, "jamesbond@example.com");
        assert_eq!(claims.role, "staff");

        assert!(authenticate(&headers, "wrong-secret").is_err());
    }
}
