#include "../include/algebra.hpp"

#include "../src/trait_impl.cpp"

int main()
{
  AlgebraicVal myQuad('x');
  myQuad = exp(myQuad, 2);
  myQuad += AlgebraicVal(2) * exp(AlgebraicVal('x'), 2);
  myQuad += 2;
  std::cout << myQuad << std::endl;
}
