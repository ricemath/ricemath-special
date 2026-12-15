--  The inverse of the regularized incomplete beta function in x (Rust module
--  beta_inc_inv). Ada port.

with Ricemath_Special.Gamma;
with Ricemath_Special.Incomplete_Beta;

generic
   with package G is new Ricemath_Special.Gamma (<>);
   with package Ib is new Ricemath_Special.Incomplete_Beta (G);
package Ricemath_Special.Beta_Inc_Inv with
    SPARK_Mode => Off
    --  SPARK_Mode Off: float arithmetic and math functions on a generic type.
is

   subtype Real is G.Real;

   package R renames G.R;

   function Beta_Inc_Inv (A, B, P : Real) return R.Result;
   --  The x in [0, 1] with I_x(a, b) = p. Units: none.
   --  Errors: Invalid_Input "a", "b", "p" in that order (shapes finite and
   --  above 0, p in [0, 1]); No_Convergence after 300 solver steps;
   --  No_Value when a value is not finite. p = 0 and p = 1 return p.

   type Solved (Ok : Boolean := False) is record
      case Ok is
         when True =>
            X, Y : Real := 0.0;

         when False =>
            Failure : Error;
      end case;
   end record;

   function Solve (A, B, Target : Real) return Solved;
   --  The root x and its complement y = 1 - x, both kept (test access).

   function Solve_Coordinate
     (A, B, Target : Real; Reflected : Boolean) return R.Result;
   --  The root of one coordinate by Newton steps inside a bracket
   --  (test access).

end Ricemath_Special.Beta_Inc_Inv;
