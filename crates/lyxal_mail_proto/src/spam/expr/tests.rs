// SPDX-License-Identifier: AGPL-3.0-only

use super::*;

fn eval(expr: &str) -> String {
    let expr = Expression::parse(expr).unwrap();
    let arena = Bump::new();
    let value = expr.eval(&EmptyResolver, &arena);
    value.to_str(&arena).to_string()
}

#[test]
fn arithmetic_and_logic() {
    assert_eq!(eval("1 + 2 * 3"), "7");
    assert_eq!(eval("(1 + 2) * 3"), "9");
    assert_eq!(eval("'a' + 'b'"), "ab");
    assert_eq!(eval("1 == 1 && 2 > 1"), "1");
}
