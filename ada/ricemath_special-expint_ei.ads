--  The exponential integrals Ein, Ei, the scaled Ei and the logarithmic
--  integral li (Rust module expint_ei), Ada port.

generic
   type Real is digits <>;
package Ricemath_Special.Expint_Ei with
    SPARK_Mode => Off
    --  SPARK_Mode Off: float arithmetic and math functions on a generic type.
is

   package R is new Results (Real);

   function Expint_Ein (X : Real) return R.Result;
   --  Ein(x) = integral from 0 to x of (1 - exp(-t)) / t. Units: none.
   --  Errors: Invalid_Input "x" when x is NaN or infinite; No_Value when
   --  the result does not fit the type (x below about -710).

   function Expint_Ei (X : Real) return R.Result;
   --  Ei(x), the principal value. Ei(0) is minus infinity.
   --  Errors: Invalid_Input "x" when x is NaN or infinite; No_Value when
   --  the result does not fit the type (x above about 709.7).

   function Expint_Ei_Scaled (X : Real) return R.Result;
   --  exp(-x) Ei(x). The value at 0 is minus infinity.
   --  Errors: Invalid_Input "x" when x is NaN or infinite.

   function Log_Integral (X : Real) return R.Result;
   --  li(x), the integral from 0 to x of 1 / ln t. li(0) = 0 and li(1) is
   --  minus infinity. Errors: Invalid_Input "x" when x is NaN, infinite or
   --  negative.

   function Log_Integral_Offset (X : Real) return R.Result;
   --  li(x) - li(2), for x >= 2.
   --  Errors: Invalid_Input "x" when x is NaN, infinite or below 2.

end Ricemath_Special.Expint_Ei;
