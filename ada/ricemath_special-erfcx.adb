with Ada.Numerics.Generic_Elementary_Functions;
with Ada.Numerics.Long_Elementary_Functions;
with Ricemath_Special.Gamma;

package body Ricemath_Special.Erfcx
  with SPARK_Mode => Off
is
   --  Float arithmetic and elementary functions use the generic real type.

   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
   package G is new Ricemath_Special.Gamma (Real);

   Sqrt_Pi : constant Long_Float :=
     Ada.Numerics.Long_Elementary_Functions.Sqrt (Ada.Numerics.Pi);

   C64 : constant Long_Float := 2.0 / Sqrt_Pi;

   Factor : constant Real := Real (C64);

   Msg : constant String := "the result is not a finite value of the type";

   function Finite (X : Real) return Boolean;

   function Finite (X : Real) return Boolean is
   begin
      return abs X <= Real'Last;
   end Finite;

   function Bad_X return R.Result;

   function Bad_X return R.Result is
   begin
      return R.Fail (Invalid_Input_Error ("x", "must be finite"));
   end Bad_X;

   function Overflow return R.Result;

   function Overflow return R.Result is
   begin
      return R.Fail (No_Value_Error (Msg));
   end Overflow;

   function Value (Y : Real) return R.Result;

   function Value (Y : Real) return R.Result is
   begin
      return (if Finite (Y) then R.Success (Y) else Overflow);
   end Value;

   function Erfcx (X : Real) return R.Result is
      F : R.Result;
   begin
      if not Finite (X) then
         return Bad_X;
      elsif X > 1.0 then
         F := E.Cfx (X);
         return (if F.Ok then Value (F.Value) else F);
      elsif X >= -1.0 then
         return Value (Math.Exp (X * X) * (1.0 - E.Series (X)));
      end if;
      F := E.Cfx (-X);
      if not F.Ok then
         return F;
      end if;
      return Value (2.0 * Math.Exp (X * X) - F.Value);
   end Erfcx;

   function Dawson (X : Real) return R.Result is
      Ax    : Real;
      X2    : Real;
      T     : Real;
      Sum   : Real;
      U     : Real;
      Added : Real;
      Next  : Real;
      Small : Boolean;
      Res   : Real;
   begin
      if not Finite (X) then
         return Bad_X;
      end if;
      Ax := abs X;
      X2 := X * X;
      Small := Ax < 6.5;
      T := (if Small then Ax else 1.0);
      Sum := T;
      U := (if Small then 0.0 else 1.0 / (2.0 * Ax * Ax));
      for N in 1 .. 511 loop
         if Small then
            T := T * X2 / Real (N);
            Added := T / Real (2 * N + 1);
         else
            Next := T * Real (2 * N - 1) * U;
            exit when Next >= T;
            T := Next;
            Added := T;
         end if;
         Sum := Sum + Added;
         exit when Added <= Sum * Real'Epsilon / 4.0;
      end loop;
      Res := (if Small then Math.Exp (-X2) * Sum else Sum / (2.0 * Ax));
      return R.Success (Real'Copy_Sign (Res, X));
   end Dawson;

   function Erfi (X : Real) return R.Result is
      H : Real;
      D : R.Result;
   begin
      if not Finite (X) then
         return Bad_X;
      end if;
      H := Math.Exp (X * X * 0.5);
      D := Dawson (X);
      if not D.Ok then
         return D;
      end if;
      return Value (((Factor * D.Value) * H) * H);
   end Erfi;

   function Log_One_Plus (X : Real) return Real;

   function Log_One_Plus (X : Real) return Real is
      Y : constant Real := 1.0 + X;
   begin
      if Y = 1.0 then
         return X;
      end if;
      return Math.Log (Y) * (X / (Y - 1.0));
   end Log_One_Plus;

   function Ln_Erfc (X : Real) return R.Result is
      F : R.Result;
   begin
      if X > Real'Last then
         return Overflow;
      elsif not Finite (X) then
         return Bad_X;
      elsif X < 0.5 then
         F := E.Erf (X);
         return (if F.Ok then Value (Log_One_Plus (-F.Value)) else F);
      end if;
      F := Erfcx (X);
      return (if F.Ok then Value (Math.Log (F.Value) - X * X) else F);
   end Ln_Erfc;

   function Normal_Cdf (X : Real) return R.Result is
      F : R.Result;
   begin
      if not Finite (X) then
         return Bad_X;
      end if;
      F := E.Erfc (-X / Math.Sqrt (2.0));
      return (if F.Ok then R.Success (F.Value * 0.5) else F);
   end Normal_Cdf;

   function Ln_Normal_Cdf (X : Real) return R.Result is
      F : R.Result;
   begin
      if not Finite (X) then
         return Bad_X;
      end if;
      if X > 0.0 then
         F := Normal_Cdf (-X);
         return (if F.Ok then R.Success (G.Ln_1p (-F.Value)) else F);
      end if;
      F := Ln_Erfc (-X / Math.Sqrt (2.0));
      return (if F.Ok then Value (F.Value - Math.Log (2.0)) else F);
   end Ln_Normal_Cdf;
end Ricemath_Special.Erfcx;
