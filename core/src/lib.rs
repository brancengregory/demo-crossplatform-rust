//! Pure Rust state and logic for the cross-platform shell.
//!
//! This crate has no UI, FFI, or platform dependencies: every shell either
//! calls it directly (desktop) or through `demo-ffi` (mobile).

use std::fmt;
use std::sync::atomic::{AtomicU32, Ordering};

static COUNT: AtomicU32 = AtomicU32::new(0);

/// A validated greeting produced by [`greeting`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Greeting {
    pub name: String,
    pub message: String,
}

/// Reasons [`greeting`] can reject its input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CoreError {
    EmptyName,
}

impl fmt::Display for CoreError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyName => formatter.write_str("name must not be empty"),
        }
    }
}

impl std::error::Error for CoreError {}

/// Builds the greeting shown by every shell.
// Owned by contract: this signature is shared verbatim with the UniFFI facade.
#[allow(clippy::needless_pass_by_value)]
#[must_use]
pub fn greet(name: String) -> String {
    format!("Hello, {name}!")
}

/// Validates `name` and returns it with its greeting.
// Owned by contract: this signature is shared verbatim with the UniFFI facade.
#[allow(clippy::needless_pass_by_value)]
pub fn greeting(name: String) -> Result<Greeting, CoreError> {
    let name = name.trim();
    if name.is_empty() {
        return Err(CoreError::EmptyName);
    }
    Ok(Greeting {
        name: name.to_owned(),
        message: greet(name.to_owned()),
    })
}

/// Returns the current counter value.
#[must_use]
pub fn get_count() -> u32 {
    COUNT.load(Ordering::SeqCst)
}

/// Advances the counter and returns the new value, saturating at `u32::MAX`.
#[must_use]
pub fn increment() -> u32 {
    let mut current = get_count();
    loop {
        let next = current.saturating_add(1);
        match COUNT.compare_exchange(current, next, Ordering::SeqCst, Ordering::SeqCst) {
            Ok(_) => return next,
            Err(actual) => current = actual,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn greet_formats_the_name() {
        assert_eq!(greet("World".to_owned()), "Hello, World!");
    }

    #[test]
    fn greeting_trims_and_returns_the_record() {
        assert_eq!(
            greeting("  Ada  ".to_owned()),
            Ok(Greeting {
                name: "Ada".to_owned(),
                message: "Hello, Ada!".to_owned(),
            })
        );
    }

    #[test]
    fn greeting_rejects_an_empty_name() {
        assert_eq!(greeting(" \t".to_owned()), Err(CoreError::EmptyName));
        assert_eq!(CoreError::EmptyName.to_string(), "name must not be empty");
    }

    #[test]
    fn increment_returns_the_new_counter_value() {
        let before = get_count();
        if before == u32::MAX {
            return;
        }
        assert_eq!(increment(), before + 1);
        assert_eq!(get_count(), before + 1);
    }
}
