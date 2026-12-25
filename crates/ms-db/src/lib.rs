//! SQLite storage layer and versioned migrations for Motion Studio.

pub fn schema_version() -> &'static str {
    "0.1.0-init"
}
