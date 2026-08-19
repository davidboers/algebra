#include "../include/algebra.hpp"

#include <cmath>
#include <memory>
#include <variant>

// Infinity

enum infinity
{
  traditional_infinity,
  negative_infinity,
  aleph,
};

infinity abs(infinity const &val)
{
  infinity n;

  switch (val)
  {
  case negative_infinity:
    n = traditional_infinity;
    break;
  default:
    n = val;
  }

  return n;
}

infinity operator-(infinity const &val)
{
  infinity n;

  switch (val)
  {
  case traditional_infinity:
    return negative_infinity;
  case negative_infinity:
    return traditional_infinity;
  case aleph:
    n = aleph;
    break;
  }

  return n;
}

std::ostream &operator<<(std::ostream &os, const infinity &inf)
{
  switch (inf)
  {
  case traditional_infinity:
    os << "inf";
    break;
  case negative_infinity:
    os << "-inf";
    break;
  case aleph:
    os << (char)2135;
    break;
  }
  return os;
}

// AlgebraicVal type

#define LIT_T long long int
#define VAR_T char

struct AlgebraicVal
{
  typedef std::variant<LIT_T, VAR_T, infinity,
                       std::unique_ptr<Monadic>,
                       std::unique_ptr<Functor>>
      Type;

  Type val;

  inline bool is_literal() const
  {
    return val.index() == 0;
  }

  // To avoid confusing the compiler
  AlgebraicVal(int literal) { val = (LIT_T)literal; }

  AlgebraicVal(LIT_T literal) { val = literal; }

  explicit AlgebraicVal(VAR_T variable_name)
  {
    val = variable_name;
  }

  AlgebraicVal(infinity infinity_type)
  {
    val = infinity_type;
  }

  AlgebraicVal(const Monadic &operation)
  {
    val = Type(std::in_place_type<std::unique_ptr<Monadic>>, operation.clone());
  }

  AlgebraicVal(const Functor &operation)
  {
    val = Type(std::in_place_type<std::unique_ptr<Functor>>, operation.clone());
  }

  AlgebraicVal(const AlgebraicVal &other)
      : val(clone_variant(other.val))
  {
  }

  AlgebraicVal(AlgebraicVal &&) noexcept = default;
  AlgebraicVal &operator=(AlgebraicVal &&) noexcept = default;

  AlgebraicVal &operator=(const AlgebraicVal &other)
  {
    if (this == &other)
      return *this;

    val = clone_variant(other.val);
    return *this;
  }

  ~AlgebraicVal() = default;

  static Type clone_variant(const Type &value)
  {
    return std::visit([](auto const &arg) -> Type {
      using T = std::decay_t<decltype(arg)>;

      if constexpr (std::is_same_v<T, std::unique_ptr<Monadic>>)
      {
        return arg ? arg->clone() : nullptr;
      }
      else if constexpr (std::is_same_v<T, std::unique_ptr<Functor>>)
      {
        return arg ? arg->clone() : nullptr;
      }
      else
      {
        return arg;
      }
    }, value);
  }

  friend std::ostream &operator<<(std::ostream &os, const AlgebraicVal &val)
  {
    std::visit(
        [&osp = os](auto &&arg) {
          using T = std::decay_t<decltype(arg)>;
          if constexpr (std::is_same_v<T, LIT_T>) {
            osp << arg;
          } else if constexpr (std::is_same_v<T, VAR_T>) {
            osp << arg;
          } else if constexpr (std::is_same_v<T, infinity>) {
            osp << arg;
          } else if constexpr (std::is_same_v<T, std::unique_ptr<Monadic>>) {
            arg->to_ascii(osp);
          } else if constexpr (std::is_same_v<T, std::unique_ptr<Functor>>) {
            arg->to_ascii(osp);
          }
        },
        val.val);
    return os;
  }
};

Monadic::Monadic(const AlgebraicVal &a, const AlgebraicVal &b)
    : a(std::make_unique<AlgebraicVal>(a)),
      b(std::make_unique<AlgebraicVal>(b))
{
}

Monadic::~Monadic() = default;

Functor::Functor(const AlgebraicVal &val)
    : val(std::make_unique<AlgebraicVal>(val))
{
}

Functor::~Functor() = default;

std::unique_ptr<Monadic> Addition::clone() const
{
  return std::make_unique<Addition>(*a, *b);
}

void Addition::to_ascii(std::ostream &os) const
{
  os << *this->a << " + " << *this->b;
}

std::unique_ptr<Monadic> Multiplication::clone() const
{
  return std::make_unique<Multiplication>(*a, *b);
}

void Multiplication::to_ascii(std::ostream &os) const
{
  os << *this->a << *this->b;
}

std::unique_ptr<Monadic> Division::clone() const
{
  return std::make_unique<Division>(*a, *b);
}

void Division::to_ascii(std::ostream &os) const
{
  os << *this->a << "/" << *this->b;
}

std::unique_ptr<Monadic> Exp::clone() const
{
  return std::make_unique<Exp>(*a, *b);
}

void Exp::to_ascii(std::ostream &os) const
{
  os << *this->a << "^(" << *this->b << ")";
}

// Trait definitions

template <>
struct monadic_trait<Addition>
{
  static AlgebraicVal combine(const AlgebraicVal &a, const AlgebraicVal &b)
  {
    if (a.is_literal() && b.is_literal())
      return AlgebraicVal(std::get<LIT_T>(a.val) + std::get<LIT_T>(b.val));

    return AlgebraicVal(Addition(a, b));
  }
};

template <>
struct monadic_trait<Subtraction>
{
  static AlgebraicVal combine(const AlgebraicVal &a, const AlgebraicVal &b)
  {
    return monadic_trait<Addition>::combine(a, -b);
  }
};

template <>
struct monadic_trait<Multiplication>
{
  static AlgebraicVal combine(const AlgebraicVal &a, const AlgebraicVal &b)
  {
    if (a.is_literal() && b.is_literal())
      return AlgebraicVal(std::get<long long int>(a.val) * std::get<long long int>(b.val));

    return AlgebraicVal(Multiplication(a, b));
  }
};

template <>
struct monadic_trait<Division>
{
  static AlgebraicVal combine(const AlgebraicVal &a, const AlgebraicVal &b)
  {
    if (b == 0)
      return AlgebraicVal(traditional_infinity);

    if (a.is_literal() && b.is_literal())
      return AlgebraicVal(std::get<LIT_T>(a.val) / std::get<LIT_T>(b.val));

    return AlgebraicVal(Division(a, b));
  }
};

template <>
struct monadic_trait<Exp>
{
  static AlgebraicVal combine(const AlgebraicVal &a, const AlgebraicVal &b)
  {
    if (a.is_literal() && b.is_literal())
    {
      return AlgebraicVal((LIT_T)std::pow(std::get<LIT_T>(a.val),
                                          std::get<LIT_T>(b.val)));
    }

    return AlgebraicVal(Exp(a, b));
  }
};

// Functors

std::unique_ptr<Functor> Abs::clone() const
{
  return std::make_unique<Abs>(*val);
}

void Abs::to_ascii(std::ostream &os) const { os << "|" << *this->val << "|"; }

std::unique_ptr<Functor> Neg::clone() const
{
  return std::make_unique<Neg>(*val);
}

void Neg::to_ascii(std::ostream &os) const
{
  os << "-" << *this->val;
}

template <>
struct functor_trait<Abs>
{
  static AlgebraicVal fmap(const AlgebraicVal &val)
  {
    return std::visit([&valr = val](auto &&arg)
                      {
      using T = std::decay_t<decltype(arg)>;
      
      if constexpr (std::is_same_v<T, LIT_T>) {
        return AlgebraicVal(std::abs(arg));
	
      } else if constexpr (std::is_same_v<T, infinity>) {
	return AlgebraicVal(abs(arg));

      } else if constexpr (std::is_same_v<T, std::unique_ptr<Neg>>) {
	return arg->val;

      } else {
	return AlgebraicVal(Abs(valr));

      } }, val.val);
  }
};

template <>
struct functor_trait<Neg>
{
  static AlgebraicVal fmap(const AlgebraicVal &val)
  {
    return std::visit([&valr = val](auto &&arg)
                      {
      using T = std::decay_t<decltype(arg)>;
      
      if constexpr (std::is_same_v<T, LIT_T>) {
        return AlgebraicVal(-arg);
	
      } else if constexpr (std::is_same_v<T, infinity>) {
	return AlgebraicVal(-arg);

      } else if constexpr (std::is_same_v<T, std::unique_ptr<Abs>>) {
	return AlgebraicVal(Neg(arg));

      } else {
	return AlgebraicVal(Neg(valr));

      } }, val.val);
  }
};

// Operator defs

// Algebraic Values

AlgebraicVal operator+(const AlgebraicVal &lhs, const AlgebraicVal &rhs)
{
  return monadic_trait<Addition>::combine(lhs, rhs);
}

AlgebraicVal operator-(const AlgebraicVal &lhs, const AlgebraicVal &rhs)
{
  return monadic_trait<Subtraction>::combine(lhs, rhs);
}

AlgebraicVal operator*(const AlgebraicVal &lhs, const AlgebraicVal &rhs)
{
  return monadic_trait<Multiplication>::combine(lhs, rhs);
}

AlgebraicVal operator/(const AlgebraicVal &lhs, const AlgebraicVal &rhs)
{
  return monadic_trait<Division>::combine(lhs, rhs);
}

AlgebraicVal exp(const AlgebraicVal &lhs, const AlgebraicVal &rhs)
{
  return monadic_trait<Exp>::combine(lhs, rhs);
}

// Logic

/*auto operator<=>(const AlgebraicVal &lhs, long int rhs) {
  switch (lhs.t) {
  case AlgebraicVal::Type::LIT:
    return lhs.lit <=> rhs;
  case AlgebraicVal::Type::INF:
    return std::strong_ordering::greater;
  case AlgebraicVal::Type::VAR:
    return
  }
  }*/

bool operator==(const AlgebraicVal &lhs, long int rhs)
{
  return std::visit([rhs](auto &&lhs_val)
                    {
    using T = std::decay_t<decltype(lhs_val)>;
      
    if constexpr (std::is_same_v<T, LIT_T>) {
      return lhs_val == rhs;
	
    } else {
      return true;
      
    } }, lhs.val);
}

// Unary

AlgebraicVal abs(AlgebraicVal const &val)
{
  return functor_trait<Abs>::fmap(val);
}

AlgebraicVal operator-(AlgebraicVal const &val)
{
  return functor_trait<Neg>::fmap(val);
}

// In-place operators

AlgebraicVal &operator+=(AlgebraicVal &lhs, const AlgebraicVal &other)
{
  lhs = lhs + other;
  return lhs;
}
