--  The inverses in x of the regularized incomplete gamma functions (Rust
--  module gamma_inv). Ada port. The root is found in Long_Float, as in Rust.

generic
   type Real is digits <>;
package Ricemath_Special.Gamma_Inv with
    SPARK_Mode => Off
    --  SPARK_Mode Off: float arithmetic and math functions on a generic type.
is

   package R is new Ricemath_Special.Results (Real);

   function Gamma_P_Inv (A, P : Real) return R.Result;
   --  The x with P(a, x) = p. Units: none.
   --  Errors: Invalid_Input "a" (finite, above 0), then "p" (finite, in
   --  [0, 1]); No_Value at p = 1 or when the root exceeds the type;
   --  No_Convergence at the step limits (2000 bracket, 200 Newton).
   --  p = 0 returns 0.

   function Gamma_Q_Inv (A, Q : Real) return R.Result;
   --  The x with Q(a, x) = q. Units: none.
   --  Errors: as Gamma_P_Inv with "q"; No_Value at q = 0. q = 1 returns 0.

end Ricemath_Special.Gamma_Inv;
