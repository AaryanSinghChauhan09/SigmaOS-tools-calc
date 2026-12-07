//! SigmaOS tools-sigmaos-tools-calc component.
//!
//! Rust implementation of `AaryanSinghChauhan09/sigmaos-tools-calc`: SigmaOS's simple calculator.
//!
//! This port implements the expression engine: tokenizer, recursive-
//! descent parser (precedence: +-, */%, unary, power, functions,
//! parentheses, constants), and safe evaluation — the logic upstream's
//! QML calculator keeps in JS.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod engine;
pub mod error;

pub use engine::{Calculator, EvalResult};
pub use error::CalcError;
