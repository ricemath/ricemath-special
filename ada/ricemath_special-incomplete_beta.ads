--  The regularized incomplete beta function and the distribution functions
--  built on it (Rust module incomplete_beta). Ada port.

with Ricemath_Special.Gamma;

generic
   with package G is new Ricemath_Special.Gamma (<>);
package Ricemath_Special.Incomplete_Beta with
    SPARK_Mode => Off
    --  SPARK_Mode Off: float arithmetic and math functions on a generic type.
is

   subtype Real is G.Real;

   package R renames G.R;

   function Beta_Inc (A, B, X : Real) return R.Result;
   --  I_x(a, b) = integral_0^x t^(a-1) (1-t)^(b-1) dt / B(a, b).
   --  Units: none. Errors: Invalid_Input "a", "b", "x" in that order
   --  (shapes finite and above 0, x in [0, 1]); No_Convergence when the
   --  continued fraction exceeds its term limit; No_Value when the result
   --  is not finite.

   function Beta_Inc_C (A, B, X : Real) return R.Result;
   --  The complement 1 - I_x(a, b), kept exact in the upper tail.
   --  Units: none. Errors: as Beta_Inc.

   function Student_T_Cdf (Df, T : Real) return R.Result;
   --  P(T <= t) for Student t with df degrees. Units: none.
   --  Errors: Invalid_Input "df" (finite, above 0) then "t" (finite);
   --  errors of Beta_Inc propagate.

   function F_Cdf (D1, D2, X : Real) return R.Result;
   --  P(F <= x). Units: none. Errors: Invalid_Input "d1", "d2" (finite,
   --  above 0) then "x" (finite, at least 0); errors of Beta_Inc propagate.

   function F_Sf (D1, D2, X : Real) return R.Result;
   --  P(F > x), kept exact in the upper tail. Units: none.
   --  Errors: as F_Cdf.

   function Binomial_Cdf (K, N, P : Real) return R.Result;
   --  P(X <= k) for whole k and n >= 0 and p in [0, 1]. Units: none.
   --  Errors: Invalid_Input "k", "n", "p" in that order; errors of
   --  Beta_Inc propagate.

   type Coordinate (Ok : Boolean := False) is record
      case Ok is
         when True =>
            A, B, Z : Real := 0.0;
            Swap    : Boolean := False;

         when False =>
            Failure : Error;
      end case;
   end record;

   function F_Coordinate (D1, D2, X : Real) return Coordinate;
   --  The beta coordinate z of the F ratio and the swap flag (test access).

end Ricemath_Special.Incomplete_Beta;
