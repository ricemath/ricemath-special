--  The beta function and its logarithm (Rust module beta). Ada port.

with Ricemath_Special.Gamma;

generic
   with package G is new Ricemath_Special.Gamma (<>);
package Ricemath_Special.Beta with
    SPARK_Mode => Off
    --  SPARK_Mode Off: float arithmetic and math functions on a generic type.
is

   subtype Real is G.Real;

   package R renames G.R;

   function Beta (A, B : Real) return R.Result;
   --  B(a, b) = Gamma(a) Gamma(b) / Gamma(a + b). Units: none.
   --  Errors: Invalid_Input "a" then "b" unless finite and above 0;
   --  No_Value on overflow.

   function Ln_Beta (A, B : Real) return R.Result;
   --  ln B(a, b) without the subtraction of large logarithms. Units: none.
   --  Errors: as Beta.

end Ricemath_Special.Beta;
