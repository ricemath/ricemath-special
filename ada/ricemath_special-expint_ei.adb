with Ada.Numerics.Long_Elementary_Functions;
with Ricemath_Special.Cf;
with Ricemath_Special.Gamma;
with Ricemath_Special.Incomplete_Gamma;

package body Ricemath_Special.Expint_Ei
  with SPARK_Mode => Off
is
   --  A port of the Rust module expint_ei: the same series, the Taylor step
   --  near the zero of Ei and the asymptotic series. The work is done in
   --  Long_Float and the result is rounded to Real.
   use Ada.Numerics.Long_Elementary_Functions;

   package G64 is new Ricemath_Special.Gamma (Long_Float);
   package Ig64 is new Ricemath_Special.Incomplete_Gamma (G64);
   package C64 is new Ricemath_Special.Cf (Long_Float);

   subtype LR is Ig64.R.Result;
   --  An internal result in Long_Float.

   Euler_Gamma      : constant Long_Float := 0.577_215_664_901_532_9;
   Ei_Asymptotic    : constant Long_Float := 40.0;
   Eps              : constant Long_Float := 2.0**(-52);
   Ei_Zero_Hi       : constant Long_Float := 0.372_507_410_781_366_6;
   Ei_Zero_Lo       : constant Long_Float := 1.314_018_341_438_602_8e-17;
   Exp_Ei_Zero      : constant Long_Float := 1.451_369_234_883_381;
   Exp_Ei_Zero_Rel  : constant Long_Float := -3.325_918_939_812_855e-17;
   Li_2             : constant Long_Float := 1.045_163_780_117_493;
   Ln_2             : constant Long_Float := 0.693_147_180_559_945_3;

   function Finite (X : Real) return Boolean
   is (abs X <= Real'Last);

   function Bad_X (Reason : String) return Error
   is (Invalid_Input_Error ("x", Reason));

   function No_Converge return LR
   is (Ig64.R.Fail
         (No_Convergence_Error
            ("the series of the exponential integral did not stop")));

   function Log1p (X : Long_Float) return Long_Float;
   function Log1p (X : Long_Float) return Long_Float is
      U : constant Long_Float := 1.0 + X;
   begin
      if U = 1.0 then
         return X;
      end if;
      return Log (U) * X / (U - 1.0);
   end Log1p;

   function Ei_Series (X : Long_Float) return LR;
   function Ei_Series (X : Long_Float) return LR is
      T : Long_Float := 1.0;
      S : Long_Float := 0.0;
   begin
      for K in 1 .. 1999 loop
         T := T * (X / Long_Float (K));
         declare
            Term : constant Long_Float := T / Long_Float (K);
         begin
            S := S + Term;
            if Term <= S * Eps / 4.0 then
               return Ig64.R.Success (S);
            end if;
         end;
      end loop;
      return No_Converge;
   end Ei_Series;

   function Ein_Series (X : Long_Float) return LR;
   function Ein_Series (X : Long_Float) return LR is
      T : Long_Float := 1.0;
      S : Long_Float := 0.0;
   begin
      for K in 1 .. 199 loop
         T := T * (-X / Long_Float (K));
         declare
            Term : constant Long_Float := -T / Long_Float (K);
         begin
            S := S + Term;
            if abs Term <= abs S * Eps / 4.0 then
               return Ig64.R.Success (S);
            end if;
         end;
      end loop;
      return No_Converge;
   end Ein_Series;

   function Ei_Taylor_Step (A, Ea, D : Long_Float) return LR;
   function Ei_Taylor_Step (A, Ea, D : Long_Float) return LR is
      C        : Long_Float := 1.0 / A;
      Inv_Fact : Long_Float := 1.0;
      Dp       : Long_Float := D;
      Sum      : Long_Float := 0.0;
   begin
      for N in 0 .. 299 loop
         declare
            Term : constant Long_Float := C * Dp / Long_Float (N + 1);
         begin
            Sum := Sum + Term;
            if N >= 2 and then abs Term <= abs Sum * Eps / 8.0 then
               return Ig64.R.Success (Ea * Sum);
            end if;
            Inv_Fact := Inv_Fact / Long_Float (N + 1);
            C := (Inv_Fact - C) / A;
            Dp := Dp * D;
         end;
      end loop;
      return No_Converge;
   end Ei_Taylor_Step;

   function Ei_Scaled_Asymptotic (X : Long_Float) return Long_Float;
   function Ei_Scaled_Asymptotic (X : Long_Float) return Long_Float is
      T : Long_Float := 1.0;
      S : Long_Float := 1.0;
   begin
      for K in 1 .. 399 loop
         declare
            Next : constant Long_Float := T * Long_Float (K) / X;
         begin
            exit when Next >= T;
            T := Next;
            S := S + T;
            exit when T <= S * Eps / 4.0;
         end;
      end loop;
      return S / X;
   end Ei_Scaled_Asymptotic;

   function Ei_Positive (X : Long_Float) return LR;
   function Ei_Positive (X : Long_Float) return LR is
   begin
      if X >= 0.25 and then X <= 0.5 then
         return
           Ei_Taylor_Step
             (Ei_Zero_Hi, Exp_Ei_Zero, (X - Ei_Zero_Hi) - Ei_Zero_Lo);
      end if;
      if X <= Ei_Asymptotic then
         declare
            S : constant LR := Ei_Series (X);
         begin
            if not S.Ok then
               return S;
            end if;
            return Ig64.R.Success (Euler_Gamma + Log (X) + S.Value);
         end;
      end if;
      declare
         Half : constant Long_Float := Exp (X / 2.0);
      begin
         return Ig64.R.Success (Ei_Scaled_Asymptotic (X) * Half * Half);
      end;
   end Ei_Positive;

   function E1_Scaled (Y : Long_Float) return LR;
   function E1_Scaled (Y : Long_Float) return LR is
      function Term (J : Positive) return C64.Pair;
      function Term (J : Positive) return C64.Pair is
         Jf : constant Long_Float := Long_Float (J);
      begin
         return (A => -Jf * Jf, B => Y + 2.0 * Jf + 1.0);
      end Term;
   begin
      if Y < 1.0 then
         declare
            E1 : constant LR := Ig64.Expint_E1 (Y);
         begin
            if not E1.Ok then
               return E1;
            end if;
            return Ig64.R.Success (Exp (Y) * E1.Value);
         end;
      end if;
      declare
         F : constant C64.R.Result :=
           C64.Continued_Fraction (Y + 1.0, Term'Access, 200_000);
      begin
         if not F.Ok then
            return Ig64.R.Fail (F.Failure);
         end if;
         return Ig64.R.Success (1.0 / F.Value);
      end;
   end E1_Scaled;

   function Finite_Value (V : LR) return LR;
   function Finite_Value (V : LR) return LR is
   begin
      if not V.Ok or else abs V.Value <= Long_Float'Last then
         return V;
      end if;
      return
        Ig64.R.Fail
          (No_Value_Error ("the result is not a finite value of the type"));
   end Finite_Value;

   function Negate (V : LR) return LR
   is (if V.Ok then Ig64.R.Success (-V.Value) else V);

   function Neg_Inf return Long_Float;
   function Neg_Inf return Long_Float is
      Big : Long_Float := Long_Float'Last;
   begin
      Big := Big * 2.0;
      return -Big;
   end Neg_Inf;

   function Ei_F64 (X : Long_Float) return LR;
   function Ei_F64 (X : Long_Float) return LR is
   begin
      if X = 0.0 then
         return Ig64.R.Success (Neg_Inf);
      end if;
      if X < 0.0 then
         return Negate (Ig64.Expint_E1 (-X));
      end if;
      return Finite_Value (Ei_Positive (X));
   end Ei_F64;

   function Ein_F64 (X : Long_Float) return LR;
   function Ein_F64 (X : Long_Float) return LR is
   begin
      if X = 0.0 then
         return Ig64.R.Success (0.0);
      end if;
      if X > 0.0 then
         if X <= 2.0 then
            return Ein_Series (X);
         end if;
         declare
            E1 : constant LR := Ig64.Expint_E1 (X);
         begin
            if not E1.Ok then
               return E1;
            end if;
            return Ig64.R.Success (E1.Value + Log (X) + Euler_Gamma);
         end;
      end if;
      declare
         Y : constant Long_Float := -X;
      begin
         if Y <= Ei_Asymptotic then
            return Negate (Ei_Series (Y));
         end if;
         declare
            P : constant LR := Ei_Positive (Y);
         begin
            if not P.Ok then
               return P;
            end if;
            return
              Finite_Value
                (Ig64.R.Success (-(P.Value - Log (Y) - Euler_Gamma)));
         end;
      end;
   end Ein_F64;

   function Ei_Scaled_F64 (X : Long_Float) return LR;
   function Ei_Scaled_F64 (X : Long_Float) return LR is
   begin
      if X = 0.0 then
         return Ig64.R.Success (Neg_Inf);
      end if;
      if X < 0.0 then
         return Negate (E1_Scaled (-X));
      end if;
      if X > Ei_Asymptotic then
         return Ig64.R.Success (Ei_Scaled_Asymptotic (X));
      end if;
      declare
         P : constant LR := Ei_Positive (X);
      begin
         if not P.Ok then
            return P;
         end if;
         return Ig64.R.Success (P.Value * Exp (-X));
      end;
   end Ei_Scaled_F64;

   function Li_F64 (X : Long_Float) return LR;
   function Li_F64 (X : Long_Float) return LR is
   begin
      if X = 0.0 then
         return Ig64.R.Success (0.0);
      end if;
      if X = 1.0 then
         return Ig64.R.Success (Neg_Inf);
      end if;
      if X >= 1.284 and then X <= 1.6487 then
         return
           Ei_Taylor_Step
             (Ei_Zero_Hi,
              Exp_Ei_Zero * (1.0 + Exp_Ei_Zero_Rel),
              Log1p ((X - Exp_Ei_Zero) / Exp_Ei_Zero) - Exp_Ei_Zero_Rel);
      end if;
      if X > 1.7 then
         declare
            S : constant LR := Ei_Scaled_F64 (Log (X));
         begin
            if not S.Ok then
               return S;
            end if;
            return Finite_Value (Ig64.R.Success (X * S.Value));
         end;
      end if;
      return Ei_F64 (Log (X));
   end Li_F64;

   function Li_Offset_F64 (X : Long_Float) return LR;
   function Li_Offset_F64 (X : Long_Float) return LR is
   begin
      if X <= 2.6 then
         declare
            D : constant Long_Float := Log1p ((X - 2.0) / 2.0);
         begin
            if D = 0.0 then
               return Ig64.R.Success (0.0);
            end if;
            return Ei_Taylor_Step (Ln_2, 2.0, D);
         end;
      end if;
      declare
         L : constant LR := Li_F64 (X);
      begin
         if not L.Ok then
            return L;
         end if;
         return Finite_Value (Ig64.R.Success (L.Value - Li_2));
      end;
   end Li_Offset_F64;

   function Neg_Inf_Real return Real;
   function Neg_Inf_Real return Real is
      Big : Real := Real'Last;
   begin
      Big := Big * 2.0;
      return -Big;
   end Neg_Inf_Real;

   function Through (V : LR) return R.Result;
   function Through (V : LR) return R.Result is
   begin
      if not V.Ok then
         return R.Fail (V.Failure);
      end if;
      if V.Value < -Long_Float (Real'Last) and then V.Value = Neg_Inf then
         return R.Success (Neg_Inf_Real);
      end if;
      if not (abs V.Value <= Long_Float (Real'Last)) then
         return
           R.Fail
             (No_Value_Error ("the result is not a finite value of the type"));
      end if;
      return R.Success (Real (V.Value));
   end Through;

   function Expint_Ein (X : Real) return R.Result is
   begin
      if not Finite (X) then
         return R.Fail (Bad_X ("must be finite"));
      end if;
      return Through (Ein_F64 (Long_Float (X)));
   end Expint_Ein;

   function Expint_Ei (X : Real) return R.Result is
   begin
      if not Finite (X) then
         return R.Fail (Bad_X ("must be finite"));
      end if;
      return Through (Ei_F64 (Long_Float (X)));
   end Expint_Ei;

   function Expint_Ei_Scaled (X : Real) return R.Result is
   begin
      if not Finite (X) then
         return R.Fail (Bad_X ("must be finite"));
      end if;
      return Through (Ei_Scaled_F64 (Long_Float (X)));
   end Expint_Ei_Scaled;

   function Log_Integral (X : Real) return R.Result is
   begin
      if not (Finite (X) and then X >= 0.0) then
         return R.Fail (Bad_X ("must be finite and at least 0"));
      end if;
      return Through (Li_F64 (Long_Float (X)));
   end Log_Integral;

   function Log_Integral_Offset (X : Real) return R.Result is
   begin
      if not (Finite (X) and then X >= 2.0) then
         return R.Fail (Bad_X ("must be finite and at least 2"));
      end if;
      return Through (Li_Offset_F64 (Long_Float (X)));
   end Log_Integral_Offset;

end Ricemath_Special.Expint_Ei;
