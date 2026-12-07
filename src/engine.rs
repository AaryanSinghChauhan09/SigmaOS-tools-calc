//! Expression engine — tokenizer + recursive-descent parser + evaluator.
//!
//! Grammar (loosest→tightest binding):
//!   expr    := term (('+'|'-') term)*
//!   term    := factor (('*'|'/'|'%') factor)*
//!   factor  := ('-'|'+') factor | power
//!   power   := postfix ('^' factor)?        (right-assoc)
//!   postfix := primary ('!')?
//!   primary := number | ident '(' args ')' | ident | '(' expr ')' | const

/// Evaluation result.
#[derive(Debug, Clone)]
pub struct EvalResult {
    /// Numeric value.
    pub value: f64,
    /// Canonical expression string (normalized).
    pub expression: String,
}

/// A calculator with history.
#[derive(Debug, Default)]
pub struct Calculator {
    /// (expression, result) history, oldest first.
    pub history: Vec<(String, f64)>,
}

impl Calculator {
    /// New calculator.
    pub fn new() -> Self {
        Self::default()
    }

    /// Evaluate an expression string.
    pub fn evaluate(&mut self, expr: &str) -> Result<EvalResult, crate::CalcError> {
        let tokens = tokenize(expr)?;
        let mut parser = Parser::new(&tokens);
        let value = parser.parse_expr()?;
        if !parser.at_end() {
            return Err(crate::CalcError::Parse(format!(
                "unexpected token {:?}",
                parser.peek()
            )));
        }
        if !value.is_finite() {
            return Err(crate::CalcError::Math("result not finite".into()));
        }
        self.history.push((expr.trim().to_string(), value));
        Ok(EvalResult {
            value,
            expression: expr.trim().to_string(),
        })
    }

    /// Clear history.
    pub fn clear_history(&mut self) {
        self.history.clear();
    }

    /// Last result.
    pub fn last(&self) -> Option<f64> {
        self.history.last().map(|(_, v)| *v)
    }
}

// ---- Tokenizer ----

#[derive(Debug, Clone, PartialEq)]
enum Tok {
    Num(f64),
    Ident(String),
    Op(char),
    LParen,
    RParen,
    Comma,
}

fn tokenize(s: &str) -> Result<Vec<Tok>, crate::CalcError> {
    let chars: Vec<char> = s.chars().collect();
    let mut toks = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        if c.is_ascii_digit() || c == '.' {
            let start = i;
            while i < chars.len()
                && (chars[i].is_ascii_digit()
                    || chars[i] == '.'
                    || chars[i] == 'e'
                    || chars[i] == 'E'
                    || ((chars[i] == '+' || chars[i] == '-')
                        && i > start
                        && (chars[i - 1] == 'e' || chars[i - 1] == 'E')))
            {
                i += 1;
            }
            let text: String = chars[start..i].iter().collect();
            let v: f64 = text
                .parse()
                .map_err(|_| crate::CalcError::Parse(format!("bad number `{text}`")))?;
            toks.push(Tok::Num(v));
            continue;
        }
        if c.is_ascii_alphabetic() {
            let start = i;
            while i < chars.len() && chars[i].is_ascii_alphabetic() {
                i += 1;
            }
            toks.push(Tok::Ident(
                chars[start..i].iter().collect::<String>().to_lowercase(),
            ));
            continue;
        }
        match c {
            '(' => toks.push(Tok::LParen),
            ')' => toks.push(Tok::RParen),
            ',' => toks.push(Tok::Comma),
            '+' | '-' | '*' | '/' | '%' | '^' | '!' => toks.push(Tok::Op(c)),
            _ => return Err(crate::CalcError::InvalidChar(c)),
        }
        i += 1;
    }
    Ok(toks)
}

// ---- Parser ----

struct Parser<'a> {
    toks: &'a [Tok],
    pos: usize,
}

impl<'a> Parser<'a> {
    fn new(toks: &'a [Tok]) -> Self {
        Self { toks, pos: 0 }
    }
    fn peek(&self) -> Option<&Tok> {
        self.toks.get(self.pos)
    }
    fn next(&mut self) -> Option<&Tok> {
        let t = self.toks.get(self.pos);
        if t.is_some() {
            self.pos += 1;
        }
        t
    }
    fn at_end(&self) -> bool {
        self.pos >= self.toks.len()
    }
    fn eat_op(&mut self, op: char) -> bool {
        if matches!(self.peek(), Some(Tok::Op(c)) if *c == op) {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    fn parse_expr(&mut self) -> Result<f64, crate::CalcError> {
        let mut v = self.parse_term()?;
        loop {
            if self.eat_op('+') {
                v += self.parse_term()?;
            } else if self.eat_op('-') {
                v -= self.parse_term()?;
            } else {
                return Ok(v);
            }
        }
    }

    fn parse_term(&mut self) -> Result<f64, crate::CalcError> {
        let mut v = self.parse_factor()?;
        loop {
            if self.eat_op('*') {
                v *= self.parse_factor()?;
            } else if self.eat_op('/') {
                let d = self.parse_factor()?;
                if d == 0.0 {
                    return Err(crate::CalcError::Math("division by zero".into()));
                }
                v /= d;
            } else if self.eat_op('%') {
                let d = self.parse_factor()?;
                if d == 0.0 {
                    return Err(crate::CalcError::Math("modulo by zero".into()));
                }
                v %= d;
            } else {
                return Ok(v);
            }
        }
    }

    fn parse_factor(&mut self) -> Result<f64, crate::CalcError> {
        if self.eat_op('-') {
            return Ok(-self.parse_factor()?);
        }
        if self.eat_op('+') {
            return self.parse_factor();
        }
        self.parse_power()
    }

    fn parse_power(&mut self) -> Result<f64, crate::CalcError> {
        let base = self.parse_postfix()?;
        if self.eat_op('^') {
            // Right-associative: exponent is a factor.
            let exp = self.parse_factor()?;
            Ok(base.powf(exp))
        } else {
            Ok(base)
        }
    }

    fn parse_postfix(&mut self) -> Result<f64, crate::CalcError> {
        let mut v = self.parse_primary()?;
        while self.eat_op('!') {
            v = factorial(v)?;
        }
        Ok(v)
    }

    fn parse_primary(&mut self) -> Result<f64, crate::CalcError> {
        match self.next() {
            Some(Tok::Num(v)) => Ok(*v),
            Some(Tok::LParen) => {
                let v = self.parse_expr()?;
                match self.next() {
                    Some(Tok::RParen) => Ok(v),
                    _ => Err(crate::CalcError::Parse("expected `)`".into())),
                }
            }
            Some(Tok::Ident(name)) => {
                let name = name.clone();
                // Constants.
                match name.as_str() {
                    "pi" => return Ok(std::f64::consts::PI),
                    "e" => return Ok(std::f64::consts::E),
                    "tau" => return Ok(std::f64::consts::TAU),
                    _ => {}
                }
                // Function call?
                if matches!(self.peek(), Some(Tok::LParen)) {
                    self.next(); // consume (
                    let mut args = Vec::new();
                    if !matches!(self.peek(), Some(Tok::RParen)) {
                        loop {
                            args.push(self.parse_expr()?);
                            if self.eat_op(',') || matches!(self.peek(), Some(Tok::Comma)) {
                                self.next();
                                continue;
                            }
                            break;
                        }
                    }
                    match self.next() {
                        Some(Tok::RParen) => {}
                        _ => return Err(crate::CalcError::Parse("expected `)` after args".into())),
                    }
                    call_function(&name, &args)
                } else {
                    Err(crate::CalcError::Parse(format!(
                        "unknown identifier `{name}`"
                    )))
                }
            }
            Some(t) => Err(crate::CalcError::Parse(format!("unexpected token {t:?}"))),
            None => Err(crate::CalcError::Parse("unexpected end of input".into())),
        }
    }
}

fn factorial(v: f64) -> Result<f64, crate::CalcError> {
    if v < 0.0 || v.fract() != 0.0 || v > 170.0 {
        return Err(crate::CalcError::Math("factorial domain".into()));
    }
    Ok((1..=v as u64).map(|i| i as f64).product())
}

fn call_function(name: &str, args: &[f64]) -> Result<f64, crate::CalcError> {
    let arity_err = |want: usize| {
        crate::CalcError::Parse(format!("{name} expects {want} arg(s), got {}", args.len()))
    };
    match name {
        "sqrt" => {
            if args.len() != 1 {
                return Err(arity_err(1));
            }
            if args[0] < 0.0 {
                return Err(crate::CalcError::Math("sqrt of negative".into()));
            }
            Ok(args[0].sqrt())
        }
        "abs" => {
            if args.len() != 1 {
                return Err(arity_err(1));
            }
            Ok(args[0].abs())
        }
        "sin" => {
            if args.len() != 1 {
                return Err(arity_err(1));
            }
            Ok(args[0].sin())
        }
        "cos" => {
            if args.len() != 1 {
                return Err(arity_err(1));
            }
            Ok(args[0].cos())
        }
        "tan" => {
            if args.len() != 1 {
                return Err(arity_err(1));
            }
            Ok(args[0].tan())
        }
        "ln" => {
            if args.len() != 1 {
                return Err(arity_err(1));
            }
            if args[0] <= 0.0 {
                return Err(crate::CalcError::Math("ln of non-positive".into()));
            }
            Ok(args[0].ln())
        }
        "log" => {
            if args.len() != 1 {
                return Err(arity_err(1));
            }
            if args[0] <= 0.0 {
                return Err(crate::CalcError::Math("log of non-positive".into()));
            }
            Ok(args[0].log10())
        }
        "exp" => {
            if args.len() != 1 {
                return Err(arity_err(1));
            }
            Ok(args[0].exp())
        }
        "floor" => {
            if args.len() != 1 {
                return Err(arity_err(1));
            }
            Ok(args[0].floor())
        }
        "ceil" => {
            if args.len() != 1 {
                return Err(arity_err(1));
            }
            Ok(args[0].ceil())
        }
        "round" => {
            if args.len() != 1 {
                return Err(arity_err(1));
            }
            Ok(args[0].round())
        }
        "min" => {
            if args.is_empty() {
                return Err(arity_err(1));
            }
            Ok(args.iter().cloned().fold(f64::INFINITY, f64::min))
        }
        "max" => {
            if args.is_empty() {
                return Err(arity_err(1));
            }
            Ok(args.iter().cloned().fold(f64::NEG_INFINITY, f64::max))
        }
        "pow" => {
            if args.len() != 2 {
                return Err(arity_err(2));
            }
            Ok(args[0].powf(args[1]))
        }
        "hypot" => {
            if args.len() != 2 {
                return Err(arity_err(2));
            }
            Ok(args[0].hypot(args[1]))
        }
        _ => Err(crate::CalcError::Parse(format!(
            "unknown function `{name}`"
        ))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn eval(s: &str) -> f64 {
        let mut c = Calculator::new();
        c.evaluate(s).unwrap().value
    }

    #[test]
    fn test_arithmetic() {
        assert_eq!(eval("1+2*3"), 7.0);
        assert_eq!(eval("(1+2)*3"), 9.0);
        assert_eq!(eval("10/4"), 2.5);
        assert_eq!(eval("10%3"), 1.0);
    }

    #[test]
    fn test_power_and_unary() {
        assert_eq!(eval("2^3^2"), 512.0); // right assoc: 2^(3^2)
        assert_eq!(eval("-3+5"), 2.0);
        assert_eq!(eval("--5"), 5.0);
    }

    #[test]
    fn test_functions() {
        assert_eq!(eval("sqrt(16)"), 4.0);
        assert_eq!(eval("abs(-7)"), 7.0);
        assert_eq!(eval("min(3,1,2)"), 1.0);
        assert_eq!(eval("pow(2,10)"), 1024.0);
        assert!((eval("pi") - std::f64::consts::PI).abs() < 1e-9);
    }

    #[test]
    fn test_factorial() {
        assert_eq!(eval("5!"), 120.0);
        assert_eq!(eval("3!+1"), 7.0);
    }

    #[test]
    fn test_errors() {
        let mut c = Calculator::new();
        assert!(c.evaluate("1/0").is_err());
        assert!(c.evaluate("sqrt(-1)").is_err());
        assert!(c.evaluate("1+").is_err());
        assert!(c.evaluate("foo(1)").is_err());
        assert!(c.evaluate("(1+2").is_err());
    }
}
