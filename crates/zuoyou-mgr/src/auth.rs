use bcrypt::{hash, verify, DEFAULT_COST};
use jsonwebtoken::{decode, encode, Algorithm, DecodingKey, EncodingKey, Header, Validation};
use rand::distributions::{Alphanumeric, DistString};
use std::env;

use crate::models::Claims;

const DEFAULT_JWT_SECRET: &str = "zuoyou-mgr-default-secret-change-in-production";
const TOKEN_EXPIRATION_HOURS: i64 = 24;

/// Hash a password using bcrypt
pub fn hash_password(password: &str) -> anyhow::Result<String> {
    let hashed = hash(password, DEFAULT_COST)?;
    Ok(hashed)
}

/// Verify a password against a hash
pub fn verify_password(password: &str, hash: &str) -> anyhow::Result<bool> {
    let valid = verify(password, hash)?;
    Ok(valid)
}

/// Generate a random password
pub fn generate_random_password(length: usize) -> String {
    Alphanumeric.sample_string(&mut rand::thread_rng(), length)
}

/// Get JWT secret from environment or use default
fn get_jwt_secret() -> String {
    env::var("JWT_SECRET").unwrap_or_else(|_| DEFAULT_JWT_SECRET.to_string())
}

/// Generate a JWT token for a user
pub fn generate_token(user_id: &str, username: &str, role: &str) -> anyhow::Result<String> {
    let secret = get_jwt_secret();
    let expiration = chrono::Utc::now()
        .checked_add_signed(chrono::Duration::hours(TOKEN_EXPIRATION_HOURS))
        .expect("valid timestamp")
        .timestamp() as usize;

    let claims = Claims {
        sub: user_id.to_string(),
        username: username.to_string(),
        role: role.to_string(),
        exp: expiration,
    };

    let token = encode(
        &Header::new(Algorithm::HS256),
        &claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )?;

    Ok(token)
}

/// Verify and decode a JWT token
pub fn verify_token(token: &str) -> anyhow::Result<Claims> {
    let secret = get_jwt_secret();
    let validation = Validation::new(Algorithm::HS256);

    let token_data = decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &validation,
    )?;

    Ok(token_data.claims)
}

/// Save admin password to file
pub fn save_admin_password(password: &str) -> anyhow::Result<()> {
    let password_file = "admin_password.txt";
    std::fs::write(password_file, format!("Admin password: {}\n", password))?;
    // Set restrictive permissions (readable only by owner)
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut perms = std::fs::metadata(password_file)?.permissions();
        perms.set_mode(0o600);
        std::fs::set_permissions(password_file, perms)?;
    }
    Ok(())
}
