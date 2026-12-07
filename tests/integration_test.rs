//! Integration tests for sigmaos-tools-sigmaos-tools-calc.

use sigmaos_tools_calc::Calculator;

fn eval(expr: &str) -> f64 {
    let mut c = Calculator::new();
    c.evaluate(expr).unwrap().value
}

#[test]
fn test_precedence() {
    assert_eq!(eval("2+3*4"), 14.0);
    assert_eq!(eval("(2+3)*4"), 20.0);
    assert_eq!(eval("10-4-3"), 3.0);
}

#[test]
fn test_functions_and_constants() {
    assert_eq!(eval("sqrt(9)+abs(-2)"), 5.0);
    assert!((eval("sin(0)") - 0.0).abs() < 1e-9);
    assert_eq!(eval("max(1,9,3)"), 9.0);
}

#[test]
fn test_history() {
    let mut c = Calculator::new();
    c.evaluate("1+1").unwrap();
    c.evaluate("2*3").unwrap();
    assert_eq!(c.history.len(), 2);
    assert_eq!(c.last(), Some(6.0));
}

#[test]
fn test_errors() {
    let mut c = Calculator::new();
    assert!(c.evaluate("").is_err() || c.evaluate(" ").is_err());
    assert!(c.evaluate("1/0").is_err());
    assert!(c.evaluate("(1").is_err());
}
