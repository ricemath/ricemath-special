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
   --  psi(x) = d ln Gamma(x) / dx; asymptotic series, pi cot reflection.
   --  Units: none. Errors: Invalid_Input "x" (not finite); No_Value (pole).
   function Trigamma (X : Real) return R.Result;
   --  psi'(x) = -psi'(1 - x) + pi^2 / sin^2(pi x) for x < 0. Units: none.
   --  Errors: as Digamma (a tiny x gives No_Value on overflow).
   function Polygamma (N : Natural; X : Real) return R.Result;
   --  The order N derivative of psi at x, N <= 64. Units: none.
   --  Formula: recurrence to z >= 10 + n, then eight Bernoulli terms.
   --  Errors: Invalid_Input "n" for n > 64 (first); "x" for NaN, infinity,
   --  or a negative x when n >= 2; No_Value at a pole or on overflow.
   function Hurwitz_Zeta (S, Q : Real) return R.Result;
   --  The sum of (q + k)^(-s) for k >= 0. Units: none.
   --  Errors: Invalid_Input "s" (finite, above 1), "q" (finite, above 0).
   function Zeta (S : Real) return R.Result;
   --  The Riemann zeta function. Units: none. Euler-Maclaurin for s >= 0;
   --  reflection for s < 0.
   --  Errors: Invalid_Input "s" for NaN or infinity; No_Value at s = 1.
   function Zetac (S : Real) return R.Result;
   --  zeta(s) - 1, exact for large s. Units: none. Errors: as Zeta.
   pragma
     Annotate
       (Gnatcheck,
        Exempt_On,
        "Recursive_Subprograms",
        "recursion is bounded by the functional equations");
   function Dilog (X : Real) return R.Result;
   pragma Annotate (Gnatcheck, Exempt_Off, "Recursive_Subprograms");
   --  The real dilogarithm Li_2(x). Units: none. Functional equations
   --  reduce x to |x| <= 1/2, then the series.
   --  Errors: Invalid_Input "x" for NaN, infinity or x > 1.
   function Dirichlet_Eta (S : Real) return R.Result;
   --  (1 - 2^(1 - s)) zeta(s). Units: none.
   --  Errors: Invalid_Input "s" for NaN or infinity; No_Value on overflow.

end Ricemath_Special.Polygamma;
