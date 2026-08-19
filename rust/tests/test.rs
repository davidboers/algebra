use algebra::{
    algtrait::Algebraic,
    operators::{
        AlgebraicVal::{Literal, Variable},
        fact, ln, power, root, sin,
    },
};

#[test]
fn test_quad() {
    let mut my_quad = Variable('x');
    my_quad = power(my_quad, Literal(2));
    my_quad += Literal(2) * power(Variable('x'), Literal(2));
    my_quad += Literal(2);
    assert_eq!(my_quad.to_ascii(), "x^(2) + 2x^(2) + 2");
    assert!(my_quad.plug_in('x', &Literal(-1)) == Literal(1))
}

#[test]
fn test_derive() {
    let mut my_func = power(Variable('x'), Literal(4));
    my_func += sin(power(Variable('x'), Literal(2)));
    my_func -= ln(Variable('x')) * power(Variable('e'), Variable('x'));
    my_func += Literal(7);

    assert_eq!(
        my_func.derive().unwrap().to_ascii(),
        "4x^(3) + 2xcos(x^(2)) - (1)/(x)*e^(x) - ln(x)e^(x)"
    );
}

#[test]
fn test_ramanujan() {
    let n = fact(Literal(4) * Variable('k')) * (Literal(1103) + (Literal(26390) * Variable('k')));
    let d =
        power(fact(Variable('k')), Literal(4)) * power(Literal(396), Literal(4) * Variable('k'));
    let mut pi_def = Literal(2) * root(Literal(2), Literal(2)) / Literal(9801) * infsum('k', n);
}
