--  Positive zeros of J_n, Y_n and J_n' for whole n (Rust module
--  bessel_zeros), Ada port.

generic
   type Real is digits <>;
package Ricemath_Special.Bessel_Zeros with
    SPARK_Mode => Off
    --  SPARK_Mode Off: float arithmetic and math functions on a generic type.
is

   package R is new Results (Real);

   type Real_Array is array (Natural range <>) of Real;

   function Bessel_J_Zero (N, K : Natural) return R.Result;
   --  The k-th positive zero of J_n. Units: dimensionless. Errors:
   --  Invalid_Input "n" when n > 100 and Invalid_Input "k" when k is 0 or
   --  more than 1000 (both text "not supported"); No_Convergence when the
   --  refinement fails.

   function Bessel_Y_Zero (N, K : Natural) return R.Result;
   --  The k-th positive zero of Y_n. Errors: as Bessel_J_Zero.

   function Bessel_J_Prime_Zero (N, K : Natural) return R.Result;
   --  The k-th positive zero of J_n'. For n = 0 the zero at x = 0 is not
   --  counted. Errors: as Bessel_J_Zero.

   procedure Bessel_J_Zeros
     (N : Natural; Values : out Real_Array; Status : out R.Result);
   --  Values (Values'First + i - 1) is the i-th zero of J_n. At most 1000
   --  values. Status.Ok is True on success (its Value is 0). Errors:
   --  Invalid_Input "n" when n > 100; Invalid_Input "out" for more than
   --  1000 values.

end Ricemath_Special.Bessel_Zeros;
