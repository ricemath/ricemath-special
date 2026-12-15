with Ada.Numerics;
with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Special.Polygamma
  with SPARK_Mode => Off
is
   use type Real;
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
   Pi                  : constant Real := Real (Ada.Numerics.Pi);
   --  The method constants of src/generated/consts.rs, each as a Long_Float.
   Pi_Squared          : constant Long_Float := 9.869_604_401_089_358;
   Ln_Pi_C             : constant Long_Float := 1.144_729_885_849_400_2;
   Digamma_Asymptotic  : constant G.Coefficients :=
     [0.083_333_333_333_333_33,
      -0.008_333_333_333_333_333,
      0.003_968_253_968_253_968,
      -0.004_166_666_666_666_667,
      0.007_575_757_575_757_576,
      -0.021_092_796_092_796_094,
      0.083_333_333_333_333_33,
      -0.443_259_803_921_568_6];
   Trigamma_Asymptotic : constant G.Coefficients :=
     [0.166_666_666_666_666_66,
      -0.033_333_333_333_333_33,
      0.023_809_523_809_523_808,
      -0.033_333_333_333_333_33,
      0.075_757_575_757_575_76,
      -0.253_113_553_113_553_1,
      1.166_666_666_666_666_7,
      -7.092_156_862_745_098];
   function Exp_M1 (X : Real) return Real;
   function Digamma_Core (X : Real) return Real;
   function Trigamma_Core (X : Real) return Real;
   function Factorial_Power (N : Natural; U : Real) return Real;
   function Zeta_Sum (S, Q, Pole_Distance : Real) return Real;

   function Finite (X : Real) return Boolean
   is (abs X <= Real'Last);
   function Bad (Name : String) return R.Result
   is (R.Fail (Invalid_Input_Error (Name, "must be finite")));
   function Pole return R.Result
   is (R.Fail (No_Value_Error ("the argument is a pole of the function")));
   function Exp_M1 (X : Real) return Real is
      --  exp(x) - 1 without cancellation (Kahan's form).
      U : constant Real := Math.Exp (X);
   begin
      if U = 1.0 then
         return X;
      end if;
      if U - 1.0 = -1.0 then
         return -1.0;
      end if;
      if not Finite (U) then
         return U;
      end if;
      return (U - 1.0) * X / Math.Log (U);
   end Exp_M1;
   --  Digamma at a finite argument that is not a pole; may be infinite.
   function Digamma_Core (X : Real) return Real is
      N  : constant Natural := (if X < 0.0 then 0 else G.Shift (X));
      S  : Real := 0.0;
      Z  : constant Real := X + Real (N);
      Rr : constant Real := 1.0 / (Z * Z);
   begin
      if X < 0.0 then
         return Digamma_Core (1.0 - X) - Pi * G.Cos_Pi (X) / G.Sin_Pi (X);
      end if;
      for I in 0 .. N - 1 loop
         S := S + 1.0 / (X + Real (I));
      end loop;
      return Math.Log (Z) - 0.5 / Z - Rr * G.Poly (Digamma_Asymptotic, Rr) - S;
   end Digamma_Core;

   --  Trigamma at a finite argument that is not a pole; may be infinite.
   function Trigamma_Core (X : Real) return Real is
      N  : constant Natural := (if X < 0.0 then 0 else G.Shift (X));
      S  : Real := 0.0;
      Z  : constant Real := X + Real (N);
      Rr : constant Real := 1.0 / (Z * Z);
      U  : constant Real := 1.0 / Z;
   begin
      if X < 0.0 then
         return -Trigamma_Core (1.0 - X) + Real (Pi_Squared) / G.Sin_Pi (X)**2;
      end if;
      for I in 0 .. N - 1 loop
         --  u * u, not a power: a tiny x overflows to No_Value.
         S := S + (1.0 / (X + Real (I))) * (1.0 / (X + Real (I)));
      end loop;
      return U + 0.5 * U * U + U * Rr * G.Poly (Trigamma_Asymptotic, Rr) + S;
   end Trigamma_Core;

   function Digamma (X : Real) return R.Result
   is (if not Finite (X)
       then Bad ("x")
       elsif G.Is_Pole (X)
       then Pole
       else G.Value (Digamma_Core (X)));
   function Trigamma (X : Real) return R.Result
   is (if not Finite (X)
       then Bad ("x")
       elsif G.Is_Pole (X)
       then Pole
       else G.Value (Trigamma_Core (X)));
   --  n! u^(n+1), multiplying scaled factors to avoid factorial overflow.
   function Factorial_Power (N : Natural; U : Real) return Real is
      Product : Real := U;
   begin
      for J in 1 .. N loop
         Product := Product * (Real (J) * U);
      end loop;
      return Product;
   end Factorial_Power;
   function Polygamma (N : Natural; X : Real) return R.Result is
      Steps  : Natural := 0;
      Sum    : Real := 0.0;
      Target : constant Real := G.XS + Real (N);
   begin
      if N = 0 then
         return Digamma (X);
      elsif N = 1 then
         return Trigamma (X);
      elsif N > 64 then
         return R.Fail (Invalid_Input_Error ("n", "must be at most 64"));
      elsif not Finite (X) then
         return Bad ("x");
      elsif G.Is_Pole (X) then
         return Pole;
      elsif X < 0.0 then
         return R.Fail (Invalid_Input_Error ("x", "must be greater than 0"));
      end if;
      while X + Real (Steps) < Target loop
         Sum := Sum + Factorial_Power (N, 1.0 / (X + Real (Steps)));
         Steps := Steps + 1;
      end loop;
      declare
         U    : constant Real := 1.0 / (X + Real (Steps));
         Base : constant Real := Factorial_Power (N - 1, U);
         Asym : Real := Base + 0.5 * (Base * (Real (N) * U));
         Term : Real := Base;
      begin
         for J in 1 .. 8 loop
            Term := Term * (Real (N + 2 * J - 2) * U / Real (2 * J - 1));
            Term := Term * (Real (N + 2 * J - 1) * U / Real (2 * J));
            Asym := Asym + Real (Trigamma_Asymptotic (J)) * Term;
         end loop;
         return G.Value (if N mod 2 = 0 then -(Asym + Sum) else Asym + Sum);
      end;
   end Polygamma;
   --  Euler-Maclaurin continuation for s /= 1, including 0 <= s < 1.
   function Zeta_Sum (S, Q, Pole_Distance : Real) return Real is
      Sum  : Real := 0.0;
      N    : Natural := 0;
      Term : Real;
   begin
      while Q + Real (N) < 10.0 + S loop
         Term := Math."**" (Q + Real (N), -S);
         Sum := Sum + Term;
         --  Large exponents can exhaust the tail before the shift.
         if not Finite (Sum) or else Term = 0.0 then
            return Sum;
         end if;
         N := N + 1;
      end loop;
      declare
         Z     : constant Real := Q + Real (N);
         Power : constant Real := Math."**" (Z, -S);
      begin
         Term := Power * (S / Z / 2.0);
         Sum := Sum + (Math."**" (Z, 1.0 - S) / Pole_Distance + 0.5 * Power);
         for J in 1 .. 8 loop
            Sum := Sum + Real (Trigamma_Asymptotic (J)) * Term;
            Term :=
              Term * ((S + Real (2 * J) - 1.0) / Z / (Real (2 * J) + 1.0));
            Term := Term * ((S + Real (2 * J)) / Z / (Real (2 * J) + 2.0));
         end loop;
         return Sum;
      end;
   end Zeta_Sum;

   function Hurwitz_Zeta (S, Q : Real) return R.Result is
   begin
      if not Finite (S) then
         return Bad ("s");
      elsif S <= 1.0 then
         return R.Fail (Invalid_Input_Error ("s", "must be greater than 1"));
      elsif not G.Check_Positive ("q", Q) then
         return G.Bad_Positive ("q");
      end if;
      return G.Value (Zeta_Sum (S, Q, S - 1.0));
   end Hurwitz_Zeta;
   function Zeta (S : Real) return R.Result is
      Half : constant Real := S * 0.5;
      Sine : constant Real := G.Sin_Pi (Half);
   begin
      if not Finite (S) then
         return Bad ("s");
      elsif S = 1.0 then
         return Pole;
      elsif S >= 0.0 then
         return G.Value (Zeta_Sum (S, 1.0, S - 1.0));
      elsif abs S < Real'Epsilon then
         --  The pole distance stays exact when 1 - s rounds to 1.
         return R.Success (-0.5);
      elsif Half = Real'Floor (Half) then
         return R.Success (0.0);
      end if;
      return
        G.Value
          (Real'Copy_Sign
             (Math.Exp
                (S
                 * Math.Log (2.0)
                 + (S - 1.0) * Real (Ln_Pi_C)
                 + Math.Log (abs Sine)
                 + G.Ln_Gamma_Core (1.0 - S)
                 + Math.Log (Zeta_Sum (1.0 - S, 1.0, -S))),
              Sine));
   end Zeta;
   function Zetac (S : Real) return R.Result is
   begin
      if not Finite (S) then
         return Bad ("s");
      elsif S >= 2.0 then
         return G.Value (Zeta_Sum (S, 2.0, S - 1.0));
      end if;
      declare
         Z : constant R.Result := Zeta (S);
      begin
         return (if Z.Ok then G.Value (Z.Value - 1.0) else Z);
      end;
   end Zetac;
   function Dilog (X : Real) return R.Result is
      Sixth : constant Real := Real (Pi_Squared) / 6.0;
      Sum   : Real := X;
      Power : Real := X;
      D     : R.Result;
      Log   : Real;
      Next  : Real;
   begin
      if not Finite (X) then
         return Bad ("x");
      elsif X > 1.0 then
         return R.Fail (Invalid_Input_Error ("x", "must be at most 1"));
      elsif X = 1.0 then
         return R.Success (Sixth);
      elsif X < -1.0 then
         D := Dilog (1.0 / X);
         Log := Math.Log (-X);
         if D.Ok then
            D := G.Value (-Sixth - 0.5 * Log * Log - D.Value);
         end if;
         return D;
      elsif X < -0.5 then
         D := Dilog (X / (X - 1.0));
         Log := G.Ln_1p (-X);
         if D.Ok then
            D := G.Value (-D.Value - 0.5 * Log * Log);
         end if;
         return D;
      elsif X > 0.5 then
         D := Dilog (1.0 - X);
         if D.Ok then
            D := G.Value (Sixth - Math.Log (X) * G.Ln_1p (-X) - D.Value);
         end if;
         return D;
      end if;
      for N in 2 .. 128 loop
         Power := Power * X;
         Next := Sum + Power / Real (N * N);
         if Next = Sum then
            return R.Success (Sum);
         end if;
         Sum := Next;
      end loop;
      return G.Value (Sum);
   end Dilog;

   function Dirichlet_Eta (S : Real) return R.Result is
      Log_Two : constant Real := Math.Log (2.0);
      Z       : constant R.Result :=
        (if S = 1.0 then R.Success (1.0) else Zeta (S));
   begin
      if not Finite (S) then
         return Bad ("s");
      elsif S = 1.0 then
         return R.Success (Log_Two);
      elsif not Z.Ok or else Z.Value = 0.0 then
         return (if Z.Ok then R.Success (0.0) else Z);
      end if;
      return G.Value (-Exp_M1 ((1.0 - S) * Log_Two) * Z.Value);
   end Dirichlet_Eta;

end Ricemath_Special.Polygamma;
