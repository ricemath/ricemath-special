--  The digamma, trigamma and polygamma functions, the Hurwitz and Riemann
--  zeta functions, the dilogarithm and the Dirichlet eta function (Rust
--  module polygamma). Ada port.

with Ricemath_Special.Gamma;

generic
   with package G is new Ricemath_Special.Gamma (<>);
package Ricemath_Special.Polygamma with
    SPARK_Mode => Off
    --  SPARK_Mode Off: float arithmetic and math functions on a generic type.
is

   subtype Real is G.Real;

   package R renames G.R;

   function Digamma (X : Real) return R.Result;
   --  psi(x) = d ln Gamma(x) / dx. Units: none.
   --  Formula: psi(x + 1) = psi(x) + 1 / x; for z >= 10
   --  psi(z) = ln z - 1 / (2 z) - sum B_2k / (2 k z^(2 k)); for x < 0
   --  psi(x) = psi(1 - x) - pi cot(pi x).
   --  Errors: Invalid_Input "x" for NaN or infinity; No_Value at a pole or
   --  on overflow.

   function Trigamma (X : Real) return R.Result;
   --  psi'(x), the derivative of Digamma. Units: none.
   --  Formula: psi'(x + 1) = psi'(x) - 1 / x^2; for x < 0
   --  psi'(x) = -psi'(1 - x) + pi^2 / sin^2(pi x).
   --  Errors: as Digamma (a tiny x gives No_Value on overflow).

   function Polygamma (N : Natural; X : Real) return R.Result;
   --  The order N derivative of psi at x, N <= 64. Units: none.
   --  Formula: recurrence to z >= 10 + n, then eight Bernoulli terms. Orders
   --  0 and 1 call Digamma and Trigamma.
   --  Errors: Invalid_Input "n" for n > 64 (first); Invalid_Input "x" for
   --  NaN, infinity, or a negative x when n >= 2; No_Value at a pole or on
   --  overflow.

   function Hurwitz_Zeta (S, Q : Real) return R.Result;
   --  The sum of (q + k)^(-s) for k >= 0. Units: none.
   --  Errors: Invalid_Input "s" (finite, above 1), then "q" (finite, above
   --  0); No_Value on overflow.

   function Zeta (S : Real) return R.Result;
   --  The Riemann zeta function for finite s. Units: none.
   --  Formula: Euler-Maclaurin for s >= 0; reflection for s < 0.
   --  Errors: Invalid_Input "s" for NaN or infinity; No_Value at s = 1 or
   --  on overflow.

   function Zetac (S : Real) return R.Result;
   --  zeta(s) - 1, exact for large s. Units: none.
   --  Errors: as Zeta.

   function Dilog (X : Real) return R.Result;
   --  The real dilogarithm Li_2(x) for finite x <= 1. Units: none.
   --  Formula: functional equations reduce x to |x| <= 1/2, then the series.
   --  Errors: Invalid_Input "x" for NaN, infinity or x > 1; No_Value on
   --  overflow.

   function Dirichlet_Eta (S : Real) return R.Result;
   --  (1 - 2^(1 - s)) zeta(s) for finite s. Units: none.
   --  Errors: Invalid_Input "s" for NaN or infinity; No_Value at an
   --  overflow of the factor or the result.

end Ricemath_Special.Polygamma;
