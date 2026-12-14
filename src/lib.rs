//! # Unofficial Appwrite Console SDK for Rust
//!
//! Personal distribution by ChiragAgg5k, generated for the Console 2.8.x API.
//! Appwrite does not publish or support this package.
//!
//! ## Installation
//!
//! Add this to your `Cargo.toml`:
//!
//! ```toml
//! [dependencies]
//! appwrite-console-unofficial = "0.2.0"
//! ```
//!
//! ## Usage
//!
//! ```rust
//! use appwrite_console::Client;
//!
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let client = Client::new()
//!         .set_endpoint("https://cloud.appwrite.io/v1")
//!         .set_project("your-project-id")
//!         .set_key("your-api-key");
//!
//!     // Use the client to make API calls
//!     Ok(())
//! }
//! ```

pub mod client;
pub mod enums;
pub mod error;
pub mod input_file;
pub mod models;
pub mod services;

// Utility modules
pub mod id;
pub mod operator;
pub mod permission;
pub mod query;
pub mod role;
pub mod topic;

// Re-export commonly used types
pub use client::Client;
pub use error::AppwriteError;
pub use input_file::InputFile;

/// Result type alias for SDK operations
pub type Result<T> = std::result::Result<T, AppwriteError>;

/// SDK version
pub const VERSION: &str = "0.2.0";

/// SDK name
pub const SDK_NAME: &str = "Console Rust";

/// SDK platform
pub const SDK_PLATFORM: &str = "console";

/// SDK language
pub const SDK_LANGUAGE: &str = "rust";
