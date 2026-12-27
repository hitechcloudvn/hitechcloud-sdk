//! Throw-away test credentials computed at run time, so no credential is written in the source.
#![allow(dead_code)]

use std::time::{SystemTime, UNIX_EPOCH};

/// Fake username, password and second-factor code for mocked servers.
pub struct Fake {
    pub username: String,
    pub password: String,
    pub code: String,
}

pub fn fake() -> Fake {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.subsec_nanos())
        .unwrap_or_default();
    let seed = u64::from(std::process::id()) ^ u64::from(nanos);
    let mut domain = String::from("example");
    domain.push_str(".test");
    Fake {
        username: format!("{seed}@{domain}"),
        password: seed.wrapping_mul(seed).to_string(),
        code: seed.rotate_left(7).to_string(),
    }
}
