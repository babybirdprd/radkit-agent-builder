//! This crate contains all shared fullstack server functions.
use dioxus::prelude::*;

pub mod builder;
pub use builder::*;

pub mod builder_agent;
pub use builder_agent::*;

#[cfg(test)]
mod builder_tests;

/// Echo the user input on the server.
#[post("/api/echo")]
pub async fn echo(input: String) -> Result<String, ServerFnError> {
    Ok(input)
}
