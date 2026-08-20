use num::pow;
use std::any::Any;
use std::ops::*;
use std::rc::Rc;

use crate::binop::{Binop, Division, Exp, Log};
use crate::functors::Fact;
use crate::infinity::Infinity::{NegativeInfinity, TraditionalInfinity};
use crate::monoids::{Max, Min};
use crate::operators::AlgebraicVal::{Bin, Imagin};
use crate::sets::{C, Set};
use crate::{
    algtrait::Algebraic,
    functors::{Abs, Cos, Functor, Neg, Sin, Tan},
    infinity::Infinity,
    monoids::{Addition, Monoid, Multiplication},
};

// Core type

/// `AlgebraicVal` is used to represent algebraic values generally.
///
/// # Integers
///
/// Integers should be represented using the `Literal` branch. This branch makes use of Rust's
/// `i128` type. Numbers outside the range of -2^128 and 2^128-1 must be represented using a series
/// of addition operations.
///
/// # Rational numbers
///
/// Rationals should be represented as fractions, e.g. `1/2` for `0.5`.
///
/// ```
/// let foo = Literal(1) / Literal(2);
/// let bar = Literal(5) / Literal(10);
///
/// asserteq!(foo, bar);
/// ```
///
/// # Real numbers
///
/// Irrational, real numbers are represented as formulae, rather than using the traditional floating
/// point system. This allows for more precise, if less efficient, handling of real values. Most
/// commonly used irrational values are easily expressed using basic formulae, as shown below. Others,
/// such as pi, are represented using abstraction. That is to say, they are referred to simply by their
/// letter alias.
///
/// ```
/// root(2, 2); // Square root of 2
/// ```
#[derive(Clone)]
pub enum AlgebraicVal {
    /// Represents an explicit integer type. Values must be between -2^128 and 2^128-1.
    /// Numbers outside of that range can be represented by chaining addition operations.
    Literal(i128),
    Variable(char),
    Imagin,
    Inf(Infinity),
    Bin(Rc<dyn Binop>),
    Mon(Rc<dyn Monoid>),
    Fun(Rc<dyn Functor>),
}

use AlgebraicVal::{Fun, Inf, Literal, Mon, Variable};

impl AlgebraicVal {
    pub fn is_neg(&self) -> bool {
        match self {
            Literal(l) => *l < 0,
            Inf(NegativeInfinity) => true,
            _ => false,
        }
    }

    pub fn plug_in(&self, letter: char, val: &AlgebraicVal) -> AlgebraicVal {
        match &self {
            Variable(l2) if letter == *l2 => val.clone(),
            Mon(monoid) => monoid.plug_in(letter, val),
            Fun(functor) => functor.plug_in(letter, val),
            _ => self.clone(),
        }
    }

    pub fn range(&self) -> Set<AlgebraicVal> {
        match &self {
            Variable(_) => C(),
            Bin(_) => todo!(),
            Mon(m) => m.range(),
            Fun(f) => f.range(),
            _ => crate::sets::singleton(self.clone()),
        }
    }
}

/// Used to represent pi. There are several hard-coded features using this macro making
/// operations with pi easier. Defined as a variable with character 'π'. For this reason,
/// do not use π as a variable name, as the library will get confused.
pub const PI: AlgebraicVal = Variable('π');
/// Used to represent 'e', or Euler's constant. There are several hard-coded features using
/// this macro making operations with pi easier. Defined as a variable with character 'π'.
/// For this reason, do not use π as a variable name, as the library will get confused.
pub const e: AlgebraicVal = Variable('e');
pub const i: AlgebraicVal = Imagin;

/// Converts a floating point number to the mathematical formula that represents it.
impl From<f64> for AlgebraicVal {
    fn from(value: f64) -> Self {
        let bits = value.to_bits();

        // in bits
        let size = 64;
        let mant_w = 52;
        let mant_mask = pow(2, mant_w) - 1;
        let bias = 1023;

        let sign = (bits >> (size - 1)) & 1;
        let rawe = (bits >> mant_w) & 0xFF;
        let mant = bits & mant_mask;

        power(Literal(-1), Literal(sign as i128))
            * Literal(mant as i128)
            * power(Literal(2), Literal((rawe - bias) as i128))
    }
}

fn lit(l: i128) -> AlgebraicVal {
    
}

// Algebraic trait

impl Algebraic for AlgebraicVal {
    fn to_ascii(&self) -> String {
        match self {
            Literal(l) => l.to_string(),
            Variable(c) => c.to_string(),
            Imagin => "i".to_string(),
            Inf(infinity) => infinity.to_ascii(),
            Bin(b) => b.to_ascii(),
            Mon(m) => m.to_ascii(),
            Fun(f) => f.to_ascii(),
        }
    }

    fn to_latex(&self) -> String {
        match self {
            Literal(l) => l.to_string(),
            Variable(c) => c.to_string(),
            Imagin => "i".to_string(),
            Inf(infinity) => infinity.to_latex(),
            Bin(b) => b.to_latex(),
            Mon(m) => m.to_latex(),
            Fun(f) => f.to_latex(),
        }
    }

    fn derive(&self) -> Option<AlgebraicVal> {
        match self {
            Literal(_) => Some(Literal(0)),
            Variable(_) => Some(Literal(1)),
            Imagin => Some(Literal(0)),
            Inf(_) => None,
            Bin(b) => b.derive(),
            Mon(m) => m.derive(),
            Fun(f) => f.derive(),
        }
    }
}

// Comparisons

impl PartialEq for AlgebraicVal {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Literal(lhs), Literal(rhs)) => lhs == rhs,
            (Variable(lhs), Variable(rhs)) => lhs == rhs,
            (Imagin, Imagin) => true,
            (Inf(lhs), Inf(rhs)) => lhs == rhs,
            (Bin(lhs), Bin(rhs)) => {
                lhs.get_x() == rhs.get_x()
                    && lhs.get_y() == rhs.get_y()
                    && lhs.type_id() == rhs.type_id()
            }
            (Mon(a), Mon(b)) => {
                ((a.get_lhs() == b.get_lhs() && a.get_rhs() == b.get_rhs())
                    || (a.get_lhs() == b.get_rhs() && a.get_rhs() == b.get_lhs()))
                    && a.type_id() == b.type_id()
            }
            (Fun(a), Fun(b)) => a.val() == b.val() && a.type_id() == b.type_id(),
            _ => false,
        }
    }
}

// Operator overloads

impl Add for AlgebraicVal {
    type Output = AlgebraicVal;

    fn add(self, other: AlgebraicVal) -> Self::Output {
        match (&self, &other) {
            (Literal(lhs), Literal(rhs)) => Literal(lhs + rhs),

            // Identity reductions
            (Literal(0), _) => other,
            (_, Literal(0)) => self,

            // Reduce to multiplication
            (Variable(x), Variable(y)) if x == y => Literal(2) * self,

            _ => Mon(Rc::new(Addition { a: self, b: other })),
        }
    }
}

impl Sub for AlgebraicVal {
    type Output = AlgebraicVal;

    fn sub(self, other: AlgebraicVal) -> AlgebraicVal {
        self + -other
    }
}

impl Mul for AlgebraicVal {
    type Output = AlgebraicVal;

    fn mul(self, other: AlgebraicVal) -> AlgebraicVal {
        match (&self, &other) {
            (Literal(lhs), Literal(rhs)) => Literal(lhs * rhs),

            // Sorting by commutativity
            (_, Literal(_)) => other.mul(self),

            // Identity reduction
            (Literal(1), _) => other,

            // Fold to zero
            (Literal(0), _) => Literal(0),

            // Reduce to exponentiation
            (Variable(x), Variable(y)) if x == y => power(self, Literal(2)),

            _ => Mon(Rc::new(Multiplication { a: self, b: other })),
        }
    }
}

impl Div for AlgebraicVal {
    type Output = AlgebraicVal;

    fn div(self, rhs: Self) -> Self::Output {
        match (self, rhs) {
            (_, Literal(0)) => Inf(TraditionalInfinity),
            (Literal(lhs), Literal(rhs)) if lhs % rhs == 0 => Literal(lhs / rhs),
            (lhs, rhs) => Bin(Rc::new(Division { a: lhs, b: rhs })),
        }
    }
}

impl std::ops::Neg for AlgebraicVal {
    type Output = AlgebraicVal;

    fn neg(self) -> AlgebraicVal {
        match self {
            Literal(l) => Literal(-l),
            Inf(inf) => Inf(-inf),
            // i?
            _ => Fun(Rc::new(Neg { val: self })),
        }
    }
}

// Assignment operators

impl AddAssign for AlgebraicVal {
    fn add_assign(&mut self, other: AlgebraicVal) {
        let old = std::mem::replace(self, Literal(0));
        *self = old + other;
    }
}

impl SubAssign for AlgebraicVal {
    fn sub_assign(&mut self, other: AlgebraicVal) {
        let old = std::mem::replace(self, Literal(0));
        *self = old - other;
    }
}

impl MulAssign for AlgebraicVal {
    fn mul_assign(&mut self, other: AlgebraicVal) {
        let old = std::mem::replace(self, Literal(0));
        *self = old * other;
    }
}

impl DivAssign for AlgebraicVal {
    fn div_assign(&mut self, other: AlgebraicVal) {
        let old = std::mem::replace(self, Literal(0));
        *self = old / other;
    }
}

// Some mathematical operations cannot be implemented as operator overloads because Rust does not have operators for them.

pub fn power(a: AlgebraicVal, b: AlgebraicVal) -> AlgebraicVal {
    match (a, b) {
        (Literal(base), Literal(p)) => Literal(num::pow(base, p as usize)),

        (base, Literal(1)) => base,

        (base, p) => Bin(Rc::new(Exp { base, p })),
    }
}

pub fn root(base: AlgebraicVal, p: AlgebraicVal) -> AlgebraicVal {
    match base {
        // This logic needs to be moved to power once equality is created.
        Literal(n) if n < 0 => Imagin,
        _ => power(base, Literal(1) / p),
    }
}

pub fn abs(val: AlgebraicVal) -> AlgebraicVal {
    match val {
        Literal(l) => Literal(l.abs()),
        Inf(inf) => Inf(inf.abs()),
        _ => Fun(Rc::new(Abs { val })),
    }
}

pub fn sin(val: AlgebraicVal) -> AlgebraicVal {
    Fun(Rc::new(Sin { val }))
}

pub fn cos(val: AlgebraicVal) -> AlgebraicVal {
    Fun(Rc::new(Cos { val }))
}

pub fn tan(val: AlgebraicVal) -> AlgebraicVal {
    Fun(Rc::new(Tan { val }))
}

pub fn log(base: AlgebraicVal, num: AlgebraicVal) -> AlgebraicVal {
    match num {
        Literal(1) => Literal(0),
        Literal(..=0) => Inf(TraditionalInfinity),
        _ => {
            if base == num {
                Literal(1)
            } else {
                Bin(Rc::new(Log { base, num }))
            }
        }
    }
}

pub fn ln(num: AlgebraicVal) -> AlgebraicVal {
    log(e, num)
}

pub fn max(lhs: AlgebraicVal, rhs: AlgebraicVal) -> AlgebraicVal {
    if lhs == rhs {
        lhs
    } else {
        Mon(Rc::new(Max { lhs, rhs }))
    }
}

pub fn min(lhs: AlgebraicVal, rhs: AlgebraicVal) -> AlgebraicVal {
    if lhs == rhs {
        lhs
    } else {
        Mon(Rc::new(Min { lhs, rhs }))
    }
}

pub fn fact(arg: AlgebraicVal) -> AlgebraicVal {
    match arg {
        Literal(n) if n <= 1 => Literal(1),
        Inf(_) => Inf(TraditionalInfinity),
        _ => Fun(Rc::new(Fact { arg })),
    }
}

// Solving

/*
enum ComparisonCondition {
    G,
    E,
    L,
}

pub fn compare(cc: ComparisonCondition, lhs: &AlgebraicVal, rhs: &AlgebraicVal) {
    intersect(lhs.range())
}
 */
