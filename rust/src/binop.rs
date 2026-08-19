use crate::{
    algtrait::Algebraic,
    operators::{
        AlgebraicVal::{self, Inf, Literal, Variable},
        ln, log, power,
    },
};

/// Binary associative operation that is not necessarily a monoid.
pub trait Binop: Algebraic {
    fn new_app(&self, x: AlgebraicVal, y: AlgebraicVal) -> AlgebraicVal;
    fn get_x(&self) -> &AlgebraicVal;
    fn get_y(&self) -> &AlgebraicVal;
}

// Division

pub struct Division {
    pub a: AlgebraicVal,
    pub b: AlgebraicVal,
}

impl Algebraic for Division {
    fn to_ascii(&self) -> String {
        format!("({})/({})", self.a.to_ascii(), self.b.to_ascii())
    }

    fn to_latex(&self) -> String {
        format!("\\frac{{{}}}{{{}}}", self.a.to_ascii(), self.b.to_ascii())
    }

    fn derive(&self) -> Option<AlgebraicVal> {
        let ap = self.a.derive()?;
        let bp = self.b.derive()?;
        Some(((ap * self.b.clone()) - (bp * self.a.clone())) / power(self.b.clone(), Literal(2)))
    }
}

impl Binop for Division {
    fn new_app(&self, x: AlgebraicVal, y: AlgebraicVal) -> AlgebraicVal {
        x / y
    }

    fn get_x(&self) -> &AlgebraicVal {
        &self.a
    }

    fn get_y(&self) -> &AlgebraicVal {
        &self.b
    }
}

// Exponents

pub struct Exp {
    pub base: AlgebraicVal,
    pub p: AlgebraicVal,
}

impl Algebraic for Exp {
    fn to_ascii(&self) -> String {
        format!("{}^({})", self.base.to_ascii(), self.p.to_ascii())
    }

    fn to_latex(&self) -> String {
        format!("{}^{{{}}}", self.base.to_latex(), self.p.to_latex())
    }

    fn derive(&self) -> Option<AlgebraicVal> {
        match self.base {
            // Not correct - properly separate constant parts from the power
            Variable('π') | Variable('e') | Literal(_) | Inf(_) => Some(
                self.p.clone() * power(self.base.clone(), self.p.clone()) * ln(self.base.clone()),
            ),
            _ => Some(self.p.clone() * power(self.base.clone(), self.p.clone() - Literal(1))),
        }
    }
}

impl Binop for Exp {
    fn new_app(&self, base: AlgebraicVal, p: AlgebraicVal) -> AlgebraicVal {
        power(base, p)
    }

    fn get_x(&self) -> &AlgebraicVal {
        &self.base
    }

    fn get_y(&self) -> &AlgebraicVal {
        &self.p
    }
}

// Logarithms

pub struct Log {
    pub base: AlgebraicVal,
    pub num: AlgebraicVal,
}

impl Algebraic for Log {
    fn to_ascii(&self) -> String {
        match self.base {
            Variable('e') => format!("ln({})", self.num.to_ascii()),
            _ => format!("log_{}({})", self.base.to_ascii(), self.num.to_ascii()),
        }
    }

    fn to_latex(&self) -> String {
        match self.base {
            Variable('e') => format!("ln\\({}\\)", self.num.to_ascii()),
            _ => format!("log_{}{{{}}}", self.base.to_ascii(), self.num.to_ascii()),
        }
    }

    fn derive(&self) -> Option<AlgebraicVal> {
        Some(Literal(1) / (self.num.clone() * ln(self.base.clone())))
    }
}

impl Binop for Log {
    fn new_app(&self, base: AlgebraicVal, num: AlgebraicVal) -> AlgebraicVal {
        log(base, num)
    }

    fn get_x(&self) -> &AlgebraicVal {
        &self.base
    }

    fn get_y(&self) -> &AlgebraicVal {
        &self.num
    }
}
