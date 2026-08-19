#ifndef ALGEBRA_H
#define ALGEBRA_H

#include <iostream>
#include <memory>

struct AlgebraicVal;

AlgebraicVal operator+(const AlgebraicVal &lhs, const AlgebraicVal &rhs);
AlgebraicVal operator-(const AlgebraicVal &lhs, const AlgebraicVal &rhs);
AlgebraicVal operator*(const AlgebraicVal &lhs, const AlgebraicVal &rhs);
AlgebraicVal operator/(const AlgebraicVal &lhs, const AlgebraicVal &rhs);
AlgebraicVal exp(const AlgebraicVal &lhs, const AlgebraicVal &rhs);

AlgebraicVal abs(AlgebraicVal const &value);
AlgebraicVal operator-(AlgebraicVal const &value);

bool operator==(const AlgebraicVal &lhs, long int rhs);
AlgebraicVal &operator+=(AlgebraicVal &lhs, const AlgebraicVal &other);

// Monoid types

struct Monadic
{
  std::unique_ptr<AlgebraicVal> a;
  std::unique_ptr<AlgebraicVal> b;

  Monadic(const AlgebraicVal &a, const AlgebraicVal &b);
  virtual ~Monadic();
  virtual std::unique_ptr<Monadic> clone() const = 0;
  virtual void to_ascii(std::ostream &os) const = 0;
};

struct Addition : Monadic
{
  Addition(const AlgebraicVal &a, const AlgebraicVal &b) : Monadic(a, b) {}
  std::unique_ptr<Monadic> clone() const override;
  void to_ascii(std::ostream &os) const override;
};

struct Subtraction : Monadic
{
  Subtraction(const AlgebraicVal &a, const AlgebraicVal &b) : Monadic(a, b) {}
  std::unique_ptr<Monadic> clone() const override;
  void to_ascii(std::ostream &os) const override;
};

struct Multiplication : Monadic
{
  Multiplication(const AlgebraicVal &a, const AlgebraicVal &b) : Monadic(a, b) {}
  std::unique_ptr<Monadic> clone() const override;
  void to_ascii(std::ostream &os) const override;
};

struct Division : Monadic
{
  Division(const AlgebraicVal &a, const AlgebraicVal &b) : Monadic(a, b) {}
  std::unique_ptr<Monadic> clone() const override;
  void to_ascii(std::ostream &os) const override;
};

struct Exp : Monadic
{
  Exp(const AlgebraicVal &a, const AlgebraicVal &b) : Monadic(a, b) {}
  std::unique_ptr<Monadic> clone() const override;
  void to_ascii(std::ostream &os) const override;
};

// Functors

struct Functor
{
  std::unique_ptr<AlgebraicVal> val;

  Functor(const AlgebraicVal &val);
  virtual ~Functor();
  virtual std::unique_ptr<Functor> clone() const = 0;
  virtual void to_ascii(std::ostream &os) const = 0;
};

struct Abs : Functor
{
  Abs(const AlgebraicVal &val) : Functor(val) {}
  std::unique_ptr<Functor> clone() const override;
  void to_ascii(std::ostream &os) const override;
};

struct Neg : Functor
{
  Neg(const AlgebraicVal &val) : Functor(val) {}
  std::unique_ptr<Functor> clone() const override;
  void to_ascii(std::ostream &os) const override;
};

// Trait declarations

template <typename T>
struct monadic_trait
{
  static AlgebraicVal combine(const AlgebraicVal &a, const AlgebraicVal &b);
};

template <typename T>
struct functor_trait
{
  static AlgebraicVal fmap(const AlgebraicVal &val);
};

// Other declarations

std::ostream &operator<<(std::ostream &os, const Functor &value);
std::ostream &operator<<(std::ostream &os, const Monadic &value);

#endif
