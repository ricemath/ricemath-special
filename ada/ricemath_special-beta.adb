with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Special.Beta
  with SPARK_Mode => Off
is

   use type Real;

   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);

   Ln_Sqrt_2pi : constant Long_Float := 0.918_938_533_204_672_8;
   --  ln(sqrt(2 pi)), the constant of src/generated/consts.rs.

   function Ln_Beta_Core (A, B : Real) return Real;
   --  ln B(a, b) for 0 < a <= b.

   function Check (A, B : Real) return R.Result;
   --  A success when both arguments are finite and above 0.

   function Ln_Beta_Core (A, B : Real) return Real is
      C : constant Real := A + B;
   begin
      --  The arguments are positive and ordered, a <= b.
      if C < G.Gamma_Limit - 2.0 then
         return
           Math.Log (G.Gamma_Core (A) * (G.Gamma_Core (B) / G.Gamma_Core (C)));
      elsif A >= G.XS then
         return
           (A - 0.5)
           * (-G.Ln_1p (B / A))
           + (B - 0.5) * (-G.Ln_1p (A / B))
           - 0.5 * Math.Log (C)
           + Real (Ln_Sqrt_2pi)
           + G.Stirling_Series (A)
           + G.Stirling_Series (B)
           - G.Stirling_Series (C);
      end if;
      return G.Ln_Gamma_Core (A) - G.Ln_Gamma_Difference (B, A);
   end Ln_Beta_Core;

   function Check (A, B : Real) return R.Result is
   begin
      if not G.Check_Positive ("a", A) then
         return G.Bad_Positive ("a");
      elsif not G.Check_Positive ("b", B) then
         return G.Bad_Positive ("b");
      end if;
      return R.Success (0.0);
   end Check;

   function Beta (A, B : Real) return R.Result is
      Bad : constant R.Result := Check (A, B);
      Lo  : constant Real := Real'Min (A, B);
      Hi  : constant Real := Real'Max (A, B);
      C   : constant Real := Lo + Hi;
   begin
      if not Bad.Ok then
         return Bad;
      elsif C < G.Gamma_Limit - 2.0 then
         return
           G.Value
             (G.Gamma_Core (Lo) * (G.Gamma_Core (Hi) / G.Gamma_Core (C)));
      end if;
      return G.Value (Math.Exp (Ln_Beta_Core (Lo, Hi)));
   end Beta;

   function Ln_Beta (A, B : Real) return R.Result is
      Bad : constant R.Result := Check (A, B);
   begin
      if not Bad.Ok then
         return Bad;
      end if;
      return G.Value (Ln_Beta_Core (Real'Min (A, B), Real'Max (A, B)));
   end Ln_Beta;

end Ricemath_Special.Beta;
