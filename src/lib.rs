#![doc = include_str!("../README.md")]

pub mod client;
pub mod error;
pub mod models;
pub mod query;
mod secret;

/// NX panel release whose OpenAPI document this crate was written against.
pub const PANEL_VERSION: &str = "0.4.0";

pub use client::{HttpOptions, NxClient, build_http_client, build_http_client_with};
pub use error::{HttpStatusError, NxError, NxResult};
pub use reqwest::{self, Method};
pub use secret::Secret;
