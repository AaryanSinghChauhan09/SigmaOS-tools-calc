//! Error types for the omacalc component.

/// Errors evaluating calculator expressions.
#[derive(Debug, thiserror::Error)]
pub enum CalcError {
    /// Tokenizer hit an invalid character.
    #[error("invalid character: {0}")]
    InvalidChar(char),

    /// Parser error (unexpected token, unbalanced parens).
    #[error("parse error: {0}")]
    Parse(String),

    /// Math domain error (sqrt of negative, div by zero, etc.).
    #[error("math error: {0}")]
    Math(String),
}
