--  The error function and its complement (Rust module erf), Ada port.

with Ricemath_Special.Cf;

generic
   type Real is digits <>;
package Ricemath_Special.Erf with
    SPARK_Mode => Off
    --  SPARK_Mode Off: float arithmetic and math functions on a generic type.
is

   package C is new Ricemath_Special.Cf (Real);

   package R renames C.R;

   function Series (X : Real) return Real;
   --  Taylor series of erf for |x| <= 1 (test access).

   function Cfx (X : Real) return R.Result;
   --  erfcx(x) for x > 1 by a continued fraction (test access).

   function Erf (X : Real) return R.Result;
   --  erf(x) = 2/sqrt(pi) * integral of exp(-t^2) from 0 to x.
   --  Units: x and the result have no unit.
   --  Errors: Invalid_Input "x" when x is NaN or infinite;
   --  No_Convergence when the continued fraction needs over 5000 terms.

   function Erfc (X : Real) return R.Result;
   --  erfc(x) = 1 - erf(x), without the subtraction for x > 1.
   --  Units: x and the result have no unit. Errors: as Erf.

end Ricemath_Special.Erf;
