use crate::{
    algtrait::Algebraic,
    operators::{
        AlgebraicVal::{self, Literal},
        cos, fact, power, sin, tan,
    },
    sets::{C, R, Set},
};

pub trait Functor: Algebraic {
    fn new_app(&self, val: AlgebraicVal) -> AlgebraicVal;
    fn val(&self) -> &AlgebraicVal;
    fn domain(&self) -> Set<AlgebraicVal>;

    fn plug_in(&self, letter: char, val: &AlgebraicVal) -> AlgebraicVal {
        self.new_app(self.val().plug_in(letter, val))
    }
}

// Absolute value

pub struct Abs {
    pub val: AlgebraicVal,
}

impl Algebraic for Abs {
    fn to_ascii(&self) -> String {
        format!("abs({})", self.val.to_ascii())
    }

    fn to_latex(&self) -> String {
        format!("abs\\({}\\)", self.val.to_latex())
    }

    fn derive(&self) -> Option<AlgebraicVal> {
        None
    }
}

impl Functor for Abs {
    fn new_app(&self, val: AlgebraicVal) -> AlgebraicVal {
        crate::operators::abs(val)
    }

    fn val(&self) -> &AlgebraicVal {
        &self.val
    }

    fn domain(&self) -> Set<AlgebraicVal> {
        C()
    }
}

// Negation

pub struct Neg {
    pub val: AlgebraicVal,
}

impl Algebraic for Neg {
    fn to_ascii(&self) -> String {
        format!("-{}", self.val.to_ascii())
    }

    fn to_latex(&self) -> String {
        format!("-{}", self.val.to_latex())
    }

    fn derive(&self) -> Option<AlgebraicVal> {
        self.val.derive().map(|x| -x)
    }
}

impl Functor for Neg {
    fn new_app(&self, val: AlgebraicVal) -> AlgebraicVal {
        -val
    }

    fn val(&self) -> &AlgebraicVal {
        &self.val
    }

    fn domain(&self) -> Set<AlgebraicVal> {
        C()
    }
}

// sin

pub struct Sin {
    pub val: AlgebraicVal,
}

impl Algebraic for Sin {
    fn to_ascii(&self) -> String {
        format!("sin({})", self.val.to_ascii())
    }

    fn to_latex(&self) -> String {
        format!("sin\\({}\\)", self.val.to_latex())
    }

    fn derive(&self) -> Option<AlgebraicVal> {
        derive_functor(self, cos(self.val.clone()))
    }
}

impl Functor for Sin {
    fn new_app(&self, val: AlgebraicVal) -> AlgebraicVal {
        sin(val)
    }

    fn val(&self) -> &AlgebraicVal {
        &self.val
    }

    fn domain(&self) -> Set<AlgebraicVal> {
        R()
    }
}

// cos

pub struct Cos {
    pub val: AlgebraicVal,
}

impl Algebraic for Cos {
    fn to_ascii(&self) -> String {
        format!("cos({})", self.val.to_ascii())
    }

    fn to_latex(&self) -> String {
        format!("cos\\({}\\)", self.val.to_latex())
    }

    fn derive(&self) -> Option<AlgebraicVal> {
        derive_functor(self, -sin(self.val.clone()))
    }
}

impl Functor for Cos {
    fn new_app(&self, val: AlgebraicVal) -> AlgebraicVal {
        cos(val)
    }

    fn val(&self) -> &AlgebraicVal {
        &self.val
    }

    fn domain(&self) -> Set<AlgebraicVal> {
        R()
    }
}

// tan

pub struct Tan {
    pub val: AlgebraicVal,
}

impl Algebraic for Tan {
    fn to_ascii(&self) -> String {
        format!("tan({})", self.val.to_ascii())
    }

    fn to_latex(&self) -> String {
        format!("tan\\({}\\)", self.val.to_latex())
    }

    fn derive(&self) -> Option<AlgebraicVal> {
        derive_functor(self, Literal(1) / power(cos(self.val.clone()), Literal(2)))
    }
}

impl Functor for Tan {
    fn new_app(&self, val: AlgebraicVal) -> AlgebraicVal {
        tan(val)
    }

    fn val(&self) -> &AlgebraicVal {
        &self.val
    }

    fn domain(&self) -> Set<AlgebraicVal> {
        todo!()
    }
}

// Factorial

pub struct Fact {
    pub arg: AlgebraicVal,
}

impl Algebraic for Fact {
    fn to_ascii(&self) -> String {
        format!("{}!", self.arg.to_ascii())
    }

    fn to_latex(&self) -> String {
        format!("{}!", self.arg.to_latex())
    }

    fn derive(&self) -> Option<AlgebraicVal> {
        todo!()
    }
}

impl Functor for Fact {
    fn new_app(&self, arg: AlgebraicVal) -> AlgebraicVal {
        fact(arg)
    }

    fn val(&self) -> &AlgebraicVal {
        &self.arg
    }

    fn domain(&self) -> Set<AlgebraicVal> {
        todo!()
    }
}

// Utils

/// Chain rule: f' for f(x) = f'(x) * x'
pub fn derive_functor<T>(fun: &T, fp: AlgebraicVal) -> Option<AlgebraicVal>
where
    T: Functor,
{
    let xp = fun.val().derive()?;
    Some(fp * xp)
}
