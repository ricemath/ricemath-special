--  Struve functions H0, H1 and modified Struve functions L0, L1
--  (Rust module struve), Ada port.

generic
   type Real is digits <>;
package Ricemath_Special.Struve with
    SPARK_Mode => Off
    --  SPARK_Mode Off: float arithmetic and math functions on a generic type.
is

   package R is new Results (Real);

   function Struve_H0 (X : Real) return R.Result;
   --  H0(x), an odd function. Units: dimensionless.
   --  Errors: Invalid_Input "x" when x is NaN or infinite.

   function Struve_H1 (X : Real) return R.Result;
   --  H1(x), an even function. Units: dimensionless.
   --  Errors: Invalid_Input "x" when x is NaN or infinite.

   function Struve_L0 (X : Real) return R.Result;
   --  L0(x), an odd function. Units: dimensionless.
   --  Errors: Invalid_Input "x" when x is NaN or infinite;
   --  No_Value when |x| is above 720 or the result does not fit the type.

   function Struve_L1 (X : Real) return R.Result;
   --  L1(x), an even function. Units: dimensionless.
   --  Errors: as Struve_L0.

end Ricemath_Special.Struve;
