use std::rc::Rc;
use std::collections::HashSet;

use crate::{
    algtrait::Algebraic,
    church::LambdaE::{VarE, AbstE, AppE},
    operators::{AlgebraicVal, AlgebraicVal::Literal},
};

pub enum LambdaE {
    VarE(char),
    AbstE(char, Rc<LambdaE>),
    AppE(Rc<LambdaE>, Rc<LambdaE>),
}

impl LambdaE {
    fn fv(&self) -> Vec<char> {
	match &self {
	    VarE(c) => vec![*c],
	    AbstE(c, m) => {
		let mut set = m.fv();
		if !set.contains(c) {
		    set.push(*c);
		}
		set
            }
	    AppE(m1, m2) => {
		let set: HashSet<_> = m1.fv().into_iter().chain(m2.fv()).collect();
		set.into_iter().collect()
	    }
	}
    }
}

/*
impl Algebraic for LambdaE {
    fn to_ascii(&self) -> String {
	
    }

    fn to_latex(&self) -> String {
    }

    fn derive(&self) -> Option<AlgebraicVal> {
    }
}*/

trait Lambda: Algebraic {
    fn fv(&self) -> Vec<char>;
    fn to_haskell(&self) -> String;

    fn to_ascii_as_arg(&self) -> String {
	format!("({})", self.to_ascii())
    }

    fn to_latex_as_arg(&self) -> String {
	format!("\\({}\\)", self.to_latex())
    }
}

// Variables

struct Var {
    c: char
}

impl Var {
    const fn new(c: char) -> Self {
	Self {c}
    }
}

impl Lambda for Var {
    fn fv(&self) -> Vec<char> {
	vec![self.c]
    }

    fn to_haskell(&self) -> String {
	self.to_ascii()
    }

    fn to_ascii_as_arg(&self) -> String {
	self.to_ascii()
    }

    fn to_latex_as_arg(&self) -> String {
	self.to_latex()
    }
}

impl Algebraic for Var {
    fn to_ascii(&self) -> String {
	self.c.to_string()
    }

    fn to_latex(&self) -> String {
	self.c.to_string()
    }

    fn derive(&self) -> Option<AlgebraicVal> {
	// Not great
	Some(Literal(1))
    }
}

// Abstractions

struct Abst<Mt: Lambda> {
    x: char,
    m: Mt,
}

impl<Mt: Lambda> Abst<Mt> {
    const fn new(x: char, m: Mt) -> Abst<Mt> {
	Abst {x, m}
    }
}

impl<Mt: Lambda> Lambda for Abst<Mt> {
    fn fv(&self) -> Vec<char> {
	let mut set = self.m.fv();
	if !set.contains(&self.x) {
	    set.push(self.x);
	}
	set
    }

    fn to_haskell(&self) -> String {
	format!("\\{} -> {}", self.x, self.m.to_haskell())
    }
}

impl<Mt: Lambda> Algebraic for Abst<Mt> {
    fn to_ascii(&self) -> String {
	format!("\\{}.{}", self.x, self.m.to_ascii())
    }

    fn to_latex(&self) -> String {
	format!("\\lambda {} \\text{{.}}{}", self.x, self.m.to_latex())
    }

    fn derive(&self) -> Option<AlgebraicVal> {
	self.m.derive()
    }
}

// Applications

struct App {
    m1: Box<dyn Lambda>,
    m2: Box<dyn Lambda>,
}

impl App {
    fn new<T1, T2>(m1: T1, m2: T2) -> Self where T1: Lambda + 'static, T2: Lambda + 'static {
	Self {m1: Box::new(m1), m2: Box::new(m2)}
    }
}

impl Lambda for App {
    fn fv(&self) -> Vec<char> {
	let set: HashSet<_> = self.m1.fv().into_iter().chain(self.m2.fv()).collect();
	set.into_iter().collect()
    }

    fn to_haskell(&self) -> String {
	self.to_ascii()
    }
}

impl Algebraic for App {
    fn to_ascii(&self) -> String {
	format!("{} {}", self.m1.to_ascii(), self.m2.to_ascii_as_arg())
    }

    fn to_latex(&self) -> String {
	format!("{} {}", self.m1.to_latex(), self.m2.to_latex_as_arg())
    }

    fn derive(&self) -> Option<AlgebraicVal> {
	todo!()
    }
}

// Rc

impl<T: Lambda> Lambda for Rc<T> {
    fn fv(&self) -> Vec<char> {
	self.as_ref().fv()
    }

    fn to_haskell(&self) -> String {
	self.as_ref().to_haskell()
    }
}

impl<T: Lambda> Algebraic for Rc<T> {
    fn to_ascii(&self) -> String { self.as_ref().to_ascii() }

    fn to_latex(&self) -> String {self.as_ref().to_latex()}

    fn derive(&self) -> Option<AlgebraicVal> {self.as_ref().derive()}
}

// Church encodings

/*
pub fn church_num(n: usize) -> Rc<dyn Lambda> {
    let f = 'f';
    let x = 'x';

    // Super inefficient
    if n == 0 {
	Rc::new(Abst::new(f, I))
    } else {
	let bdy = App::new(Var::new(f), church_num(n-1).as_ref());
	Rc::new(Abst::new(f, Abst::new(x, bdy)))
    }
}*/

// Standard terms

/// The identity function (λx.x).
static I: Abst<Var> = Abst::new('x', Var::new('x'));

/// λx.λy.λz.x y (y z)
pub fn S() -> Abst<Abst<Abst<App>>> {
    Abst::new('x', Abst::new('y', Abst::new('z',
					    App::new(App::new(Var::new('x'), Var::new('z')), App::new(Var::new('y'), Var::new('z')))
    )))
}

/// First in pair (λx.λy.x).
static K: Abst<Abst<Var>> = Abst::new('x', Abst::new('y', Var::new('x')));

/// λx.λy.λz.x (y z)
pub fn B() -> Abst<Abst<Abst<App>>> {
    Abst::new('x', Abst::new('y', Abst::new('z',
					    App::new(Var::new('x'), App::new(Var::new('y'), Var::new('z')))
    )))
}

/// λx.λy.λz.x z y
pub fn C() -> Abst<Abst<Abst<App>>> {
    Abst::new('x', Abst::new('y', Abst::new('z',
					    App::new(App::new(Var::new('x'), Var::new('z')), Var::new('y'))
    )))
}

/// λx.λy.x y y
pub fn W() -> Abst<Abst<App>> {
    Abst::new('x', Abst::new('y',
			     App::new(App::new(Var::new('x'), Var::new('y')), Var::new('y'))
    ))
}

/// Also known as ω (little Omega). λx.x x
pub fn U() -> Abst<App> {
    Abst::new('x', App::new(Var::new('x'), Var::new('x')))
}

/// Has no normal form.
pub fn Omega() -> App {
    App::new(U(), U())
}

// Visitors

mod visit {
    use crate::church::*;
    
    pub trait Visitor<T> {
	fn visit_var(&mut self, v: &Var) -> T;
	fn visit_abst<P>(&mut self, a: &Abst<P>) -> T where P: Lambda;
	fn visit_app(&mut self, a: &App) -> T;
    }
}

use visit::*;

struct Currier;
impl Visitor<String> for Currier {
    fn visit_var(&mut self, v: &Var) -> String {
	v.to_ascii()
    }

    fn visit_abst<P>(&mut self, a: &Abst<P>) -> String where P: Lambda {
	a.to_ascii()
    }

    fn visit_app(&mut self, a: &App) -> String {
	a.to_ascii()
    }
}
