//! `UniFFI` facade over `demo-core`.
//!
//! The core stays free of FFI macros; this crate owns the exported function
//! signatures, the serializable record, and the error mapped across the boundary.

use std::fmt;

use demo_core::CoreError;
use uniffi::{Record, setup_scaffolding};

setup_scaffolding!();

/// Serializable greeting record returned across the FFI boundary.
#[derive(Debug, Clone, PartialEq, Eq, Record)]
pub struct Greeting {
    pub name: String,
    pub message: String,
    pub count: u32,
}

/// Serializable error returned across the FFI boundary.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Error)]
pub enum DemoError {
    EmptyName,
}

impl fmt::Display for DemoError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyName => formatter.write_str("name must not be empty"),
        }
    }
}

impl std::error::Error for DemoError {}

impl From<CoreError> for DemoError {
    fn from(error: CoreError) -> Self {
        match error {
            CoreError::EmptyName => Self::EmptyName,
        }
    }
}

/// Builds the greeting shown by the mobile shells.
#[uniffi::export]
#[must_use]
pub fn greet(name: String) -> String {
    demo_core::greet(name)
}

/// Returns the current counter value.
#[uniffi::export]
#[must_use]
pub fn get_count() -> u32 {
    demo_core::get_count()
}

/// Advances the counter and returns the new value.
#[uniffi::export]
#[must_use]
pub fn increment() -> u32 {
    demo_core::increment()
}

/// Returns the serializable greeting record, including the current count.
#[uniffi::export]
pub fn greeting(name: String) -> Result<Greeting, DemoError> {
    let greeting = demo_core::greeting(name)?;
    Ok(Greeting {
        name: greeting.name,
        message: greeting.message,
        count: demo_core::get_count(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exports_greet_and_the_record() {
        assert_eq!(greet("World".to_owned()), "Hello, World!");
        let result = greeting("  Ada  ".to_owned());
        assert!(result.is_ok());
        let Ok(greeting) = result else {
            return;
        };
        assert_eq!(greeting.name, "Ada");
        assert_eq!(greeting.message, "Hello, Ada!");
    }

    #[test]
    fn exports_the_error() {
        assert_eq!(greeting("  ".to_owned()), Err(DemoError::EmptyName));
        assert_eq!(DemoError::EmptyName.to_string(), "name must not be empty");
    }

    #[test]
    fn exports_the_counter() {
        let before = get_count();
        if before == u32::MAX {
            return;
        }
        let after = increment();
        assert_eq!(after, before + 1);
        assert_eq!(get_count(), after);
        assert_eq!(greeting("World".to_owned()).map(|g| g.count), Ok(after));
    }
}
