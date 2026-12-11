//! Validation Utilities
//!
//! This module provides validation traits and helpers for domain entities
//! and DTOs.

use std::collections::HashMap;

pub use crate::error::{ValidationError, ValidationErrors};
use crate::error::Result;
use validator::{Validate, ValidationErrors as ValidatorErrors};

/// Trait for types that can be validated
pub trait Validatable {
    /// Validate the instance and return any errors
    fn validate(&self) -> Result<()> {
        let mut errors = ValidationErrors::new();
        self.validate_into(&mut errors);
        errors.into_result()
    }

    /// Validate into an existing ValidationErrors collection
    fn validate_into(&self, errors: &mut ValidationErrors);
}

/// Trait for cross-field validation
pub trait CrossFieldValidatable {
    /// Validate cross-field constraints
    fn validate_cross_fields(&self, errors: &mut ValidationErrors);
}

/// Validation rule builder for fluent validation
pub struct ValidationRuleBuilder<'a> {
    errors: &'a mut ValidationErrors,
    field_name: String,
    value: Option<serde_json::Value>,
}

impl<'a> ValidationRuleBuilder<'a> {
    pub fn new(errors: &'a mut ValidationErrors, field_name: impl Into<String>) -> Self {
        Self {
            errors,
            field_name: field_name.into(),
            value: None,
        }
    }

    pub fn with_value(mut self, value: impl serde::Serialize) -> Self {
        self.value = serde_json::to_value(value).ok();
        self
    }

    pub fn required(mut self, message: impl Into<String>) -> Self {
        if self.value.is_none() || matches!(self.value, Some(serde_json::Value::Null)) {
            self.errors.add(ValidationError::new(
                &self.field_name,
                "required",
                message,
            ));
        }
        self
    }

    pub fn min_length(mut self, min: usize, message: impl Into<String>) -> Self {
        if let Some(serde_json::Value::String(s)) = &self.value {
            if s.len() < min {
                self.errors.add(ValidationError::new(
                    &self.field_name,
                    "min_length",
                    message,
                ));
            }
        }
        self
    }

    pub fn max_length(mut self, max: usize, message: impl Into<String>) -> Self {
        if let Some(serde_json::Value::String(s)) = &self.value {
            if s.len() > max {
                self.errors.add(ValidationError::new(
                    &self.field_name,
                    "max_length",
                    message,
                ));
            }
        }
        self
    }

    pub fn pattern(mut self, pattern: &regex::Regex, message: impl Into<String>) -> Self {
        if let Some(serde_json::Value::String(s)) = &self.value {
            if !pattern.is_match(s) {
                self.errors.add(ValidationError::new(
                    &self.field_name,
                    "pattern",
                    message,
                ));
            }
        }
        self
    }

    pub fn email(mut self, message: impl Into<String>) -> Self {
        static EMAIL_REGEX: once_cell::sync::Lazy<regex::Regex> = once_cell::sync::Lazy::new(|| {
            regex::Regex::new(r"^[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}$").unwrap()
        });
        self = self.pattern(&EMAIL_REGEX, message);
        self
    }

    pub fn url(mut self, message: impl Into<String>) -> Self {
        if let Some(serde_json::Value::String(s)) = &self.value {
            if url::Url::parse(s).is_err() {
                self.errors.add(ValidationError::new(
                    &self.field_name,
                    "url",
                    message,
                ));
            }
        }
        self
    }

    pub fn uuid(mut self, message: impl Into<String>) -> Self {
        if let Some(serde_json::Value::String(s)) = &self.value {
            if uuid::Uuid::parse_str(s).is_err() {
                self.errors.add(ValidationError::new(
                    &self.field_name,
                    "uuid",
                    message,
                ));
            }
        }
        self
    }

    pub fn range<T: PartialOrd + for<'de> serde::Deserialize<'de>>(mut self, min: T, max: T, message: impl Into<String>) -> Self
    where
        T: serde::Serialize,
    {
        if let Some(val) = &self.value {
            if let Ok(num) = serde_json::from_value::<T>(val.clone()) {
                if num < min || num > max {
                    self.errors.add(ValidationError::new(
                        &self.field_name,
                        "range",
                        message,
                    ));
                }
            }
        }
        self
    }

    pub fn one_of<T: PartialEq + serde::Serialize + for<'de> serde::Deserialize<'de>>(mut self, allowed: &[T], message: impl Into<String>) -> Self {
        if let Some(val) = &self.value {
            if let Ok(v) = serde_json::from_value::<T>(val.clone()) {
                if !allowed.iter().any(|a| a == &v) {
                    self.errors.add(ValidationError::new(
                        &self.field_name,
                        "one_of",
                        message,
                    ));
                }
            }
        }
        self
    }

    pub fn custom<F>(mut self, f: F, message: impl Into<String>) -> Self
    where
        F: FnOnce(&serde_json::Value) -> bool,
    {
        if let Some(val) = &self.value {
            if !f(val) {
                self.errors.add(ValidationError::new(
                    &self.field_name,
                    "custom",
                    message,
                ));
            }
        }
        self
    }
}

/// Extension trait for ValidationErrors from validator crate
pub trait ValidatorErrorsExt {
    fn into_koreos_errors(self) -> ValidationErrors;
}

impl ValidatorErrorsExt for ValidatorErrors {
    fn into_koreos_errors(self) -> ValidationErrors {
        let mut errors = ValidationErrors::new();
        for (field, field_errors) in self.field_errors() {
            for error in field_errors {
                errors.add(ValidationError {
                    field: field.to_string(),
                    code: error.code.to_string(),
                    message: error.message.as_ref().map(|m| m.to_string()).unwrap_or_else(|| "Validation failed".to_string()),
                    value: None,
                });
            }
        }
        errors
    }
}

/// Validate a struct using the validator crate and convert errors
pub fn validate_struct<T: Validate>(value: &T) -> Result<()> {
    value.validate().map_err(|e| e.into_koreos_errors().into())
}

/// Common validation patterns (as string constants for validator crate)
pub mod patterns {
    /// Email regex pattern
    pub const EMAIL: &str = r"^[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}$";
    /// Slug regex pattern (lowercase, alphanumeric, hyphens)
    pub const SLUG: &str = r"^[a-z0-9]+(?:-[a-z0-9]+)*$";
    /// Color hex regex pattern (#RRGGBB)
    pub const COLOR_HEX: &str = r"^#[0-9a-fA-F]{6}$";
    /// UUID regex pattern
    pub const UUID: &str = r"^[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}$";
    /// ULID regex pattern
    pub const ULID: &str = r"^[0-9A-HJKMNP-TV-Z]{26}$";
    /// Semantic version regex pattern
    pub const SEMVER: &str = r"^\d+\.\d+\.\d+(?:-[\w.]+)?(?:\+[\w.]+)?$";
}

/// Validate a slug (lowercase, alphanumeric, hyphens)
pub fn validate_slug(slug: &str) -> Result<()> {
    use regex::Regex;
    static SLUG_REGEX: once_cell::sync::Lazy<Regex> = once_cell::sync::Lazy::new(|| Regex::new(patterns::SLUG).unwrap());
    if SLUG_REGEX.is_match(slug) {
        Ok(())
    } else {
        Err(crate::error::Error::Validation {
            message: "Invalid slug format. Use lowercase letters, numbers, and hyphens only.".to_string(),
        })
    }
}

/// Validate a color hex code
pub fn validate_color_hex(color: &str) -> Result<()> {
    use regex::Regex;
    static COLOR_HEX_REGEX: once_cell::sync::Lazy<Regex> = once_cell::sync::Lazy::new(|| Regex::new(patterns::COLOR_HEX).unwrap());
    if COLOR_HEX_REGEX.is_match(color) {
        Ok(())
    } else {
        Err(crate::error::Error::Validation {
            message: "Invalid color format. Use #RRGGBB format.".to_string(),
        })
    }
}

/// Validate a semantic version
pub fn validate_semver(version: &str) -> Result<()> {
    use regex::Regex;
    static SEMVER_REGEX: once_cell::sync::Lazy<Regex> = once_cell::sync::Lazy::new(|| Regex::new(patterns::SEMVER).unwrap());
    if SEMVER_REGEX.is_match(version) {
        Ok(())
    } else {
        Err(crate::error::Error::Validation {
            message: "Invalid semantic version format.".to_string(),
        })
    }
}

/// Validate that a string is not empty or whitespace only
pub fn validate_not_empty(field: &str, value: &str) -> Result<()> {
    if value.trim().is_empty() {
        Err(crate::error::Error::Validation {
            message: format!("{} cannot be empty", field),
        })
    } else {
        Ok(())
    }
}

/// Validate string length
pub fn validate_length(field: &str, value: &str, min: usize, max: usize) -> Result<()> {
    let len = value.chars().count();
    if len < min {
        Err(crate::error::Error::Validation {
            message: format!("{} must be at least {} characters", field, min),
        })
    } else if len > max {
        Err(crate::error::Error::Validation {
            message: format!("{} must be at most {} characters", field, max),
        })
    } else {
        Ok(())
    }
}

/// Validate that a value is one of the allowed values
pub fn validate_one_of<T: PartialEq + std::fmt::Display>(field: &str, value: &T, allowed: &[T]) -> Result<()> {
    if allowed.contains(value) {
        Ok(())
    } else {
        Err(crate::error::Error::Validation {
            message: format!("{} must be one of: {}", field, allowed.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(", ")),
        })
    }
}

/// Validation context for collecting multiple validation results
pub struct ValidationContext {
    errors: HashMap<String, Vec<ValidationError>>,
}

impl ValidationContext {
    pub fn new() -> Self {
        Self {
            errors: HashMap::new(),
        }
    }

    pub fn add_error(&mut self, field: impl Into<String>, error: ValidationError) {
        self.errors.entry(field.into()).or_default().push(error);
    }

    pub fn add_field_error(&mut self, field: impl Into<String> + Clone, code: impl Into<String>, message: impl Into<String>) {
        let field_str = field.clone().into();
        self.add_error(field, ValidationError::new(field_str, code, message));
    }

    pub fn has_errors(&self) -> bool {
        !self.errors.is_empty()
    }

    pub fn error_count(&self) -> usize {
        self.errors.values().map(|v| v.len()).sum()
    }

    pub fn into_errors(self) -> ValidationErrors {
        let mut all_errors = Vec::new();
        for (field, errors) in self.errors {
            for mut error in errors {
                if error.field.is_empty() {
                    error.field = field.clone();
                }
                all_errors.push(error);
            }
        }
        ValidationErrors(all_errors)
    }

    pub fn into_result(self) -> Result<()> {
        self.into_errors().into_result()
    }
}

impl Default for ValidationContext {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_slug() {
        assert!(validate_slug("my-project").is_ok());
        assert!(validate_slug("my-project-123").is_ok());
        assert!(validate_slug("MyProject").is_err());
        assert!(validate_slug("my project").is_err());
        assert!(validate_slug("").is_err());
    }

    #[test]
    fn test_validate_color_hex() {
        assert!(validate_color_hex("#ff0000").is_ok());
        assert!(validate_color_hex("#00ff00").is_ok());
        assert!(validate_color_hex("#0000ff").is_ok());
        assert!(validate_color_hex("ff0000").is_err());
        assert!(validate_color_hex("#gggggg").is_err());
    }

    #[test]
    fn test_validate_semver() {
        assert!(validate_semver("1.0.0").is_ok());
        assert!(validate_semver("1.2.3-beta.1").is_ok());
        assert!(validate_semver("2.0.0+build.123").is_ok());
        assert!(validate_semver("1.0").is_err());
        assert!(validate_semver("v1.0.0").is_err());
    }

    #[test]
    fn test_validate_not_empty() {
        assert!(validate_not_empty("name", "hello").is_ok());
        assert!(validate_not_empty("name", "").is_err());
        assert!(validate_not_empty("name", "   ").is_err());
    }

    #[test]
    fn test_validate_length() {
        assert!(validate_length("name", "hello", 1, 10).is_ok());
        assert!(validate_length("name", "hi", 3, 10).is_err());
        assert!(validate_length("name", "this is very long", 1, 10).is_err());
    }

    #[test]
    fn test_validate_one_of() {
        assert!(validate_one_of("status", &"active", &["active", "inactive"]).is_ok());
        assert!(validate_one_of("status", &"pending", &["active", "inactive"]).is_err());
    }

    #[test]
    fn test_validation_context() {
        let mut ctx = ValidationContext::new();
        ctx.add_field_error("email", "invalid", "Invalid email");
        ctx.add_field_error("name", "required", "Name is required");
        assert!(ctx.has_errors());
        assert_eq!(ctx.error_count(), 2);
        let errors = ctx.into_errors();
        assert_eq!(errors.len(), 2);
    }
}