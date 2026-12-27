--  Bessel functions of real order: J, Y, I, K and the scaled I and K
--  (Rust module bessel_real), Ada port.

generic
   type Real is digits <>;
package Ricemath_Special.Bessel_Real with
    SPARK_Mode => Off
    --  SPARK_Mode Off: float arithmetic and math functions on a generic type.
is

   package R is new Results (Real);

   type JY_Pair is record
      J, Y : Real := 0.0;
   end record;
   --  J_nu(x) and Y_nu(x) from one call.

   type IK_Pair is record
      I, K : Real := 0.0;
   end record;
   --  I_nu(x) and K_nu(x) from one call.

   function Bessel_J_Nu (Nu, X : Real) return R.Result;
   --  J_nu(x), |nu| <= 200, 0 <= x <= 100000. Units: dimensionless.
   --  Errors: Invalid_Input "nu" or "x" outside the range; No_Value
   --  ("not supported") for negative non-whole nu at x = 0 and where the
   --  series loses digits (x large, or nu near a whole number).

   function Bessel_Y_Nu (Nu, X : Real) return R.Result;
   --  Y_nu(x). Infinite at x = 0 for whole nu and for nu > 0. Errors: as
   --  Bessel_J_Nu, and No_Value when the result does not fit the type.

   function Bessel_I_Nu (Nu, X : Real) return R.Result;
   --  I_nu(x). Errors: Invalid_Input "nu" or "x"; No_Value for negative
   --  non-whole nu at x = 0 and when the result does not fit the type.

   function Bessel_K_Nu (Nu, X : Real) return R.Result;
   --  K_nu(x). Infinite at x = 0. Errors: Invalid_Input "nu" or "x";
   --  No_Value when the result does not fit the type (small x).

   function Bessel_I_Nu_Scaled (Nu, X : Real) return R.Result;
   --  exp(-x) I_nu(x). Errors: as Bessel_I_Nu.

   function Bessel_K_Nu_Scaled (Nu, X : Real) return R.Result;
   --  exp(x) K_nu(x). Errors: as Bessel_K_Nu.

   procedure Bessel_JY_Nu
     (Nu, X : Real; Pair : out JY_Pair; Status : out R.Result);
   --  J_nu(x) and Y_nu(x). Status.Ok is True on success (its Value is 0).
   --  Errors: as Bessel_J_Nu and Bessel_Y_Nu.

   procedure Bessel_IK_Nu
     (Nu, X : Real; Pair : out IK_Pair; Status : out R.Result);
   --  I_nu(x) and K_nu(x). Errors: as Bessel_I_Nu and Bessel_K_Nu.

end Ricemath_Special.Bessel_Real;
