with Ada.Numerics;
with Ada.Numerics.Generic_Elementary_Functions;
with Ada.Numerics.Long_Elementary_Functions;

package body Ricemath_Special.Erf
  with SPARK_Mode => Off
is

   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);

   package Long_Math renames Ada.Numerics.Long_Elementary_Functions;

   C64 : constant Long_Float := 2.0 / Long_Math.Sqrt (Ada.Numerics.Pi);
   --  2 / sqrt(pi), the Rust FRAC_2_SQRT_PI, built in Long_Float.

   Frac_2_Sqrt_Pi : constant Real := Real (C64);

   function Series (X : Real) return Real is
      X2   : constant Real := X * X;
      T    : Real := X;
      Sum  : Real := X;
      N    : Natural := 0;
      Four : constant Real := 4.0;
      Term : Real;
   begin
      loop
         N := N + 1;
         T := -T * X2 / Real (N);
         Term := T / Real (2 * N + 1);
         Sum := Sum + Term;
         exit when abs Term <= abs Sum * Real'Epsilon / Four;
      end loop;
      return Sum * Frac_2_Sqrt_Pi;
   end Series;

   function Cfx (X : Real) return R.Result is
      function Term (J : Positive) return C.Pair;

      function Term (J : Positive) return C.Pair is
      begin
         return (A => Real (J) * 0.5, B => X);
      end Term;

      F : constant R.Result := C.Continued_Fraction (X, Term'Access, 5000);
   begin
      if not F.Ok then
         return F;
      end if;
      return R.Success ((Frac_2_Sqrt_Pi * 0.5) / F.Value);
   end Cfx;

   function Check_Finite (X : Real) return Boolean;
   --  False for NaN and for infinity.

   function Check_Finite (X : Real) return Boolean is
   begin
      return abs X <= Real'Last;
   end Check_Finite;

   function Bad_X return R.Result;

   function Bad_X return R.Result is
   begin
      return R.Fail (Invalid_Input_Error ("x", "must be finite"));
   end Bad_X;

   function Value (Y : Real) return R.Result;
   --  Match Rust error::value after the calculation.

   function Value (Y : Real) return R.Result is
   begin
      if abs Y <= Real'Last then
         return R.Success (Y);
      end if;
      return
        R.Fail
          (No_Value_Error ("the result is not a finite value of the type"));
   end Value;

   function Erf (X : Real) return R.Result is
   begin
      if not Check_Finite (X) then
         return Bad_X;
      end if;
      if abs X <= 1.0 then
         return Value (Series (X));
      end if;
      declare
         F : constant R.Result := Cfx (abs X);
      begin
         if not F.Ok then
            return F;
         end if;
         declare
            E : constant Real := Math.Exp (-(X * X)) * F.Value;
         begin
            return Value (Real'Copy_Sign (1.0 - E, X));
         end;
      end;
   end Erf;

   function Erfc (X : Real) return R.Result is
   begin
      if not Check_Finite (X) then
         return Bad_X;
      end if;
      if abs X <= 1.0 then
         return Value (1.0 - Series (X));
      end if;
      declare
         F : constant R.Result := Cfx (abs X);
      begin
         if not F.Ok then
            return F;
         end if;
         declare
            E : constant Real := Math.Exp (-(X * X)) * F.Value;
         begin
            return Value (if X > 0.0 then E else 2.0 - E);
         end;
      end;
   end Erfc;

end Ricemath_Special.Erf;
