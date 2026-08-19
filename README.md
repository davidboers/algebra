In this repository I have conducted/am conducting several expirements with highly abstract, dynamic algebra in two static programming languages: C++ and Rust. I also intend to expand to Haskell. This was motivated by another project where I needed to interpret user-inputted commands and algorithms, including in statically typed, compiled languages. Short of creating a whole new programming language, its pretty hard to do this. Handling high-order functions is hard, especially when their memory usage and return types are unpredictable.

The basic model I use is easily translatable into new languages. It basically involves wrapper types that handle all algebraic values, both known and unknown, and functions that return and take algebraic variables. Below is the core type in Rust.

```rust
enum AlgebraicValue {
       Literal(i128),   // For non-Rust users, i128 is a 128-bit signed integer type.
       Variable(char),  // For unspecified variables.
       
       Inf,             // Certain special values, such as infinity and `i` for imaginary
       Imagin,          // numbers, are represented using special branches.

       Bin(Rc<dyn Binop>),      // Abstract operations, such as monoids and functors, are 
       Mon(Rc<dyn Monoid>),     // represented as high order functions, and must be
       Fun(Rc<dyn Functor>),    // carefully managed to ensure type safety.
}
```