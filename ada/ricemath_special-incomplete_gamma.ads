--  The regularized incomplete gamma functions P(a, x) and Q(a, x) and the
--  exponential integrals (Rust module incomplete_gamma). Ada port.

with Ricemath_Special.Gamma;

generic
   with package G is new Ricemath_Special.Gamma (<>);
package Ricemath_Special.Incomplete_Gamma with
    SPARK_Mode => Off
    --  SPARK_Mode Off: float arithmetic and math functions on a generic type.
is

   subtype Real is G.Real;

   package R renames G.R;

   type Tails (Ok : Boolean := False) is record
      case Ok is
         when True =>
            P, Q : Real := 0.0;

         when False =>
            Failure : Error;
      end case;
   end record;

   function Gamma_Pq (A, X : Real) return Tails;
   --  Both tails with the checks in signature order (crate-internal use).

   function Exp_M1 (X : Real) return Real;
   --  exp(x) - 1, accurate for a small x.

   function Gamma_P (A, X : Real) return R.Result;
   --  P(a, x) = integral_0^x t^(a-1) exp(-t) dt / Gamma(a). Units: none.
   --  Errors: Invalid_Input "a" (finite, above 0), then "x" (finite, at
   --  least 0, not negative zero); No_Convergence at 200000 terms;
   --  No_Value when a tail is not finite. P(a, 0) = 0.

   function Gamma_Q (A, X : Real) return R.Result;
   --  Q(a, x) = 1 - P(a, x), exact in the upper tail. Units: none.
   --  Errors: as Gamma_P. Q(a, 0) = 1.

   function Expint_En (N : Natural; X : Real) return R.Result;
   --  E_n(x) = integral_1^inf exp(-x t) / t^n dt. Units: none.
   --  Errors: Invalid_Input "n" (at most 1000), then "x" (finite, at least
   --  0); No_Value at x = 0 with n <= 1 or for a result that is not finite;
   --  No_Convergence at the term limit of the series or the fraction.

   function Expint_E1 (X : Real) return R.Result;
   --  E_1(x) = integral_x^inf exp(-t) / t dt. Units: none.
   --  Errors: as Expint_En with n = 1.

end Ricemath_Special.Incomplete_Gamma;
