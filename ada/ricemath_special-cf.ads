--  Crate-internal continued fraction (Rust module cf), Ada port.

generic
   type Real is digits <>;
package Ricemath_Special.Cf with
    SPARK_Mode => Off
    --  SPARK_Mode Off: float arithmetic on a generic type.
is

   package R is new Results (Real);

   type Pair is record
      A, B : Real;
   end record;

   function Continued_Fraction
     (B0        : Real;
      Terms     : not null access function (J : Positive) return Pair;
      Max_Terms : Positive) return R.Result;
   --  Modified Lentz method: f = b0 + a1 / (b1 + a2 / (b2 + ...)).
   --  Units: those of the terms. Errors: No_Convergence when the stop
   --  rule |delta - 1| <= epsilon is not met within Max_Terms terms.

end Ricemath_Special.Cf;
