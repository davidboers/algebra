use crate::{
    algtrait::Algebraic,
    operators::{
        AlgebraicVal::{self},
        max, min,
    },
    sets::{C, Set},
};

/// A monoid is a class of binary associative operations.
pub trait Monoid: Algebraic {
    fn new_app(&self, lhs: AlgebraicVal, rhs: AlgebraicVal) -> AlgebraicVal;
    fn get_lhs(&self) -> &AlgebraicVal;
    fn get_rhs(&self) -> &AlgebraicVal;
    fn domain(&self) -> Set<AlgebraicVal>;
    //fn range(&self) -> Set<AlgebraicVal>;

    fn plug_in(&self, letter: char, val: &AlgebraicVal) -> AlgebraicVal {
        let new_lhs = self.get_lhs().plug_in(letter, val);
        let new_rhs = self.get_rhs().plug_in(letter, val);
        self.new_app(new_lhs, new_rhs)
    }
}

// Addition

pub struct Addition {
    pub a: AlgebraicVal,
    pub b: AlgebraicVal,
}

impl Algebraic for Addition {
    fn to_ascii(&self) -> String {
        let sn = if self.b.is_neg() { "-" } else { "+" };
        let bp = if self.b.is_neg() {
            self.b.to_ascii()[1..].to_string()
        } else {
            self.b.to_ascii()
        };
        format!("{} {} {}", self.a.to_ascii(), sn, bp)
    }

    fn to_latex(&self) -> String {
        let sn = if self.b.is_neg() { "-" } else { "+" };
        format!("{} {} {}", self.a.to_latex(), sn, self.b.to_latex())
    }

    fn derive(&self) -> Option<AlgebraicVal> {
        let ap = self.a.derive()?;
        let bp = self.b.derive()?;
        Some(ap + bp)
    }
}

impl Monoid for Addition {
    fn new_app(&self, lhs: AlgebraicVal, rhs: AlgebraicVal) -> AlgebraicVal {
        lhs + rhs
    }

    fn get_lhs(&self) -> &AlgebraicVal {
        &self.a
    }

    fn get_rhs(&self) -> &AlgebraicVal {
        &self.b
    }

    fn domain(&self) -> Set<AlgebraicVal> {
        C()
    }
}

// Multiplication

pub struct Multiplication {
    pub a: AlgebraicVal,
    pub b: AlgebraicVal,
}

impl Algebraic for Multiplication {
    fn to_ascii(&self) -> String {
        format!("{}{}", self.a.to_ascii(), self.b.to_ascii())
    }

    fn to_latex(&self) -> String {
        format!("{}{}", self.a.to_latex(), self.b.to_latex())
    }

    fn derive(&self) -> Option<AlgebraicVal> {
        let u = self.a.clone();
        let v = self.b.clone();
        Some((u.derive()? * v) + (u * self.b.derive()?))
    }
}

impl Monoid for Multiplication {
    fn new_app(&self, lhs: AlgebraicVal, rhs: AlgebraicVal) -> AlgebraicVal {
        lhs * rhs
    }

    fn get_lhs(&self) -> &AlgebraicVal {
        &self.a
    }

    fn get_rhs(&self) -> &AlgebraicVal {
        &self.b
    }

    fn domain(&self) -> Set<AlgebraicVal> {
        C()
    }
}

// Min and max

pub struct Max {
    pub lhs: AlgebraicVal,
    pub rhs: AlgebraicVal,
}

impl Algebraic for Max {
    fn to_ascii(&self) -> String {
        format!("max({}, {})", self.lhs.to_ascii(), self.rhs.to_ascii())
    }

    fn to_latex(&self) -> String {
        format!("max\\({}, {}\\)", self.lhs.to_latex(), self.rhs.to_latex())
    }

    fn derive(&self) -> Option<AlgebraicVal> {
        None
    }
}

impl Monoid for Max {
    fn new_app(&self, lhs: AlgebraicVal, rhs: AlgebraicVal) -> AlgebraicVal {
        max(lhs, rhs)
    }

    fn get_lhs(&self) -> &AlgebraicVal {
        &self.lhs
    }

    fn get_rhs(&self) -> &AlgebraicVal {
        &self.rhs
    }

    fn domain(&self) -> Set<AlgebraicVal> {
        C()
    }
}

pub struct Min {
    pub lhs: AlgebraicVal,
    pub rhs: AlgebraicVal,
}

impl Algebraic for Min {
    fn to_ascii(&self) -> String {
        format!("min({}, {})", self.lhs.to_ascii(), self.rhs.to_ascii())
    }

    fn to_latex(&self) -> String {
        format!("min\\({}, {}\\)", self.lhs.to_latex(), self.rhs.to_latex())
    }

    fn derive(&self) -> Option<AlgebraicVal> {
        None
    }
}

impl Monoid for Min {
    fn new_app(&self, lhs: AlgebraicVal, rhs: AlgebraicVal) -> AlgebraicVal {
        min(lhs, rhs)
    }

    fn get_lhs(&self) -> &AlgebraicVal {
        &self.lhs
    }

    fn get_rhs(&self) -> &AlgebraicVal {
        &self.rhs
    }

    fn domain(&self) -> Set<AlgebraicVal> {
        C()
    }
}
