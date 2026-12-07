//! sigmaos-tools-calc — simple calculator CLI.

use sigmaos_tools_calc::Calculator;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        eprintln!("usage: sigmaos-tools-calc <expression>");
        std::process::exit(1);
    }
    let expr = args.join(" ");
    let mut calc = Calculator::new();
    match calc.evaluate(&expr) {
        Ok(r) => println!("{} = {}", r.expression, r.value),
        Err(e) => {
            eprintln!("sigmaos-tools-calc: {e}");
            std::process::exit(1);
        }
    }
}
