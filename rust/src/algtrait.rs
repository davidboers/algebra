use crate::operators::AlgebraicVal::{self};

pub trait Algebraic {
    fn to_ascii(&self) -> String;
    fn to_latex(&self) -> String;
    fn derive(&self) -> Option<AlgebraicVal>;
}

// Derivatives

pub enum Derivative {}

// Programatic functions

pub struct Function<T, R> {
    name: String,
    f: fn(T) -> R,
}

impl<T, R> Function<T, R> {
    pub fn run(&self, x: T) -> R {
        (self.f)(x)
    }
}

impl<T, R> Algebraic for Function<T, R> {
    fn to_ascii(&self) -> String {
        format!("{}(x)", self.name)
    }

    fn to_latex(&self) -> String {
        format!("{}\\(x\\)", self.name)
    }

    fn derive(&self) -> Option<AlgebraicVal> {
        todo!()
    }
}
