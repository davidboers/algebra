use std::{any, ptr::null, rc::Rc};

use crate::{
    algtrait::Algebraic,
    functors::Functor,
    infinity::{
        Infinity::{Aleph, TraditionalInfinity},
        cc,
    },
    operators::AlgebraicVal::{self, Fun, Inf, Literal, Mon, Variable},
    sets::RuleCombination::{Never, Stronger},
};

#[derive(Clone)]
pub struct Set<T> {
    symbol: Option<String>,
    card: AlgebraicVal,
    is_member: Rc<dyn Fn(&T) -> bool>,
}

/// Set of all natural numbers (including 0)
pub fn N<T: NumericSetMember>() -> Set<T> {
    Set {
        symbol: Some("N".to_string()),
        card: Inf(Aleph),
        // Always returns true because `usize` is bound by 0 in the lower end.
        is_member: Rc::new(|_| true),
    }
}

/// Set of all integers
pub fn Z() -> Set<isize> {
    Set {
        symbol: Some("Z".to_string()),
        card: Inf(Aleph),
        // Always returns true because `isize` is restricted to integers.
        is_member: Rc::new(|_| true),
    }
}

/// Set of all rational numbers
pub fn Q() -> Set<f64> {
    Set {
        symbol: Some("Q".to_string()),
        card: Inf(Aleph),
        // This is not the ideal way to create this set. Floating point integers are really
        // just rationals, because irrationals cannot be represented in data. But people often
        // use floats to represent irrationals, so this results in unpredictable behavior.
        is_member: Rc::new(|_| true),
    }
}

/// Set of all real numbers
pub fn R() -> Set<AlgebraicVal> {
    Set {
        symbol: Some("R".to_string()),
        card: cc(),
        is_member: Rc::new(|_| todo!()),
    }
}

/// Set of all real numbers
pub fn C<T>() -> Set<T> {
    Set {
        symbol: Some("C".to_string()),
        card: cc(),
        is_member: Rc::new(|_| true),
    }
}

pub fn null_set<T>() -> Set<T> {
    Set {
        symbol: Some("{}".to_string()),
        card: Literal(0),
        is_member: Rc::new(|_| false),
    }
}

pub fn singleton<T>(item: T) -> Set<T>
where
    T: PartialEq + Clone + 'static,
{
    let stored_item = Rc::new(item);
    Set {
        symbol: None,
        card: Literal(1),
        is_member: Rc::new(move |x| x == stored_item.as_ref()),
    }
}

// Members

trait NumericSetMember {
    fn is_rational(&self) -> bool;
    fn is_real(&self) -> bool;
}

// Algebraic

impl<T> Set<T> {
    fn to_ascii(&self) -> String {
        match &self.symbol {
            Some(name) => name.clone(),
            None => format!("{{}}"),
        }
    }

    fn to_latex(&self) -> String {
        match &self.symbol {
            Some(name) => match name.as_str() {
                "N" | "Z" | "Q" | "R" | "C" => format!("\\mathbb{{{}}}", name),
                "{}" => "\\varnothing".to_string(),
                _ => name.clone(),
            },
            None => "e34iuebgierhjb".to_string(),
        }
    }
}

// Rules

#[derive(PartialEq, Copy, Clone)]
enum Test {
    GE,
    EQ,
    LE,
}

struct Rule<T: Ord> {
    pred: Test,
    comparator: T,
}

enum RuleCombination<T: Ord> {
    Never,
    Stronger(Rule<T>),
    Restrict(Rule<T>, Rule<T>),
}

impl<T: Ord> Rule<T> {
    fn run(&self, val: &T) -> bool {
        match &self.pred {
            Test::GE => val >= &self.comparator,
            Test::EQ => val == &self.comparator,
            Test::LE => val <= &self.comparator,
        }
    }

    fn compose(self, other: Rule<T>) -> RuleCombination<T> {
        match (self.pred, other.pred) {
            (Test::GE, Test::GE) => Stronger(Rule {
                pred: Test::GE,
                comparator: std::cmp::max(self.comparator, other.comparator),
            }),

            (Test::GE, Test::EQ) => match self.comparator.cmp(&other.comparator) {
                std::cmp::Ordering::Less => Stronger(other),
                std::cmp::Ordering::Equal => Stronger(other),
                std::cmp::Ordering::Greater => Never,
            },

            (Test::GE, Test::LE) => todo!(),
            (Test::EQ, Test::GE) => todo!(),

            (Test::EQ, Test::EQ) => {
                if self.comparator == other.comparator {
                    Stronger(self)
                } else {
                    Never
                }
            }

            (Test::EQ, Test::LE) => todo!(),
            (Test::LE, Test::GE) => todo!(),
            (Test::LE, Test::EQ) => todo!(),

            (Test::LE, Test::LE) => Stronger(Rule {
                pred: Test::LE,
                comparator: std::cmp::min(self.comparator, other.comparator),
            }),
        }
    }
}

// Cardinality

pub struct Card<T> {
    set: Set<T>,
}

impl<T> Algebraic for Card<T> {
    fn to_ascii(&self) -> String {
        format!("||{}||", self.set.to_ascii())
    }

    fn to_latex(&self) -> String {
        format!("||{}||", self.set.to_latex())
    }

    fn derive(&self) -> Option<AlgebraicVal> {
        Some(Literal(1))
    }
}

// Intersection

pub struct Intersect<T> {
    lhs: Set<T>,
    rhs: Set<T>,
}

impl<T> Algebraic for Intersect<T> {
    fn to_ascii(&self) -> String {
        format!(
            "{} `intersect` {}",
            self.lhs.to_ascii(),
            self.rhs.to_ascii()
        )
    }

    fn to_latex(&self) -> String {
        format!("{} \\cap {}", self.lhs.to_latex(), self.rhs.to_latex())
    }

    fn derive(&self) -> Option<AlgebraicVal> {
        todo!()
    }
}

/*
fn intersect<T>(lhs: &Set<T>, rhs: &Set<T>) -> Set<T>
where
    T: Clone + 'static,
{
    let lhs_owned = Rc::new(lhs.clone());
    let rhs_owned = Rc::new(rhs.clone());
    Set {
        symbol: format!("{}'", lhs.to_ascii()),
        card: lhs.card
            - card(Mon(Rc::new(Intersect {
                lhs: lhs.clone(),
                rhs: rhs.clone(),
            }))),
        is_member: Rc::new(move |x| (lhs_owned.is_member)(x) && (rhs_owned.is_member)(x)),
    }
}
     */

/*
enum ComparisonCondition {
    G,
    GE,
    E,
    LE,
    L,
}

fn intersect_by(cc: ComparisonCondition, lhs: &AlgebraicVal, rhs: &AlgebraicVal) {
    match cc {
        ComparisonCondition::GE => union(rhs.range(), set_greater_than(rhs)),
        ComparisonCondition::LE => intersect_by(ComparisonCondition::GE, rhs, lhs),
        ComparisonCondition::L => intersect_by(ComparisonCondition::G, rhs, lhs),
    }
}

fn set_greater_than<T: Ord + Clone>(input: T, range: Set<T>) -> Set<T> {
    if range.card == Literal(0) {
        null_set()
    } else {
        let input_owned = Rc::new(input.clone());
        Set {
            symbol: None,
            card: Inf(TraditionalInfinity),
            is_member: Rc::new(move |t| {
                Rule {
                    pred: Test::G,
                    comparator: input_owned,
                }
                .run(t)
            }),
        }
    }
}
 */
