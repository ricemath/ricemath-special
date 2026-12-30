with Ada.Numerics;
with Ada.Numerics.Generic_Elementary_Functions;
with Ada.Numerics.Long_Elementary_Functions;

package body Ricemath_Special.Stable
  with SPARK_Mode => Off
is
   --  Float arithmetic and elementary functions use the generic real type.

   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);

   function C_Log1p (X : Long_Float) return Long_Float
   with Import, Convention => C, External_Name => "log1p";

   function C_Expm1 (X : Long_Float) return Long_Float
   with Import, Convention => C, External_Name => "expm1";

   function C_Sin (X : Long_Float) return Long_Float
   with Import, Convention => C, External_Name => "sin";

   function C_Pow (X, Y : Long_Float) return Long_Float
   with Import, Convention => C, External_Name => "pow";

   function C_Floor (X : Long_Float) return Long_Float
   with Import, Convention => C, External_Name => "floor";

   function C_Round (X : Long_Float) return Long_Float
   with Import, Convention => C, External_Name => "round";

   --  The C library gives the same results as the libm of the Rust code
   --  for the functions that Ada does not offer (log1p, expm1) and for
   --  sin, pow and round, which differ from the Ada rules in the last digit.

   function Ln_1p (X : Real) return Real
   is (Real (C_Log1p (Long_Float (X))));

   function Exp_M1 (X : Real) return Real
   is (Real (C_Expm1 (Long_Float (X))));

   function Sin (X : Real) return Real
   is (Real (C_Sin (Long_Float (X))));

   function Infinity return Real;
   --  Positive infinity, made at run time.

   function Infinity return Real is
      Big : Real := Real'Last;
   begin
      Big := Big * 2.0;
      return Big;
   end Infinity;

   function Not_A_Number return Real;

   function Not_A_Number return Real is
      Inf  : constant Real := Infinity;
      Zero : Real := 0.0;
   begin
      Zero := Inf - Inf;
      return Zero;
   end Not_A_Number;

   function Is_NaN (X : Real) return Boolean
   is (X /= X);

   function Finite (X : Real) return Boolean
   is (abs X <= Real'Last);

   function Ln2 return Real
   is (Real (Ada.Numerics.Long_Elementary_Functions.Log (2.0)));

   function Bad (Name, Reason : String) return R.Result
   is (R.Fail (Invalid_Input_Error (Name, Reason)));

   function Log1p_Exp (X : Real) return Real is
   begin
      if X > 0.0 then
         return X + Ln_1p (Math.Exp (-X));
      end if;
      return Ln_1p (Math.Exp (X));
   end Log1p_Exp;

   function Log1m_Exp (X : Real) return R.Result is
   begin
      if Is_NaN (X) or else X > 0.0 then
         return Bad ("x", "must be at most 0");
      elsif X = 0.0 then
         return R.Success (-Infinity);
      elsif X > -Ln2 then
         return R.Success (Math.Log (-Exp_M1 (X)));
      end if;
      return R.Success (Ln_1p (-Math.Exp (X)));
   end Log1m_Exp;

   function Log_Add_Exp (A, B : Real) return Real is
   begin
      if Is_NaN (A) or else Is_NaN (B) then
         return Not_A_Number;
      elsif A = B then
         return A + Ln2;
      end if;
      return Real'Max (A, B) + Log1p_Exp (-abs (A - B));
   end Log_Add_Exp;

   function Log_Sub_Exp (A, B : Real) return R.Result is
      D : R.Result;
   begin
      if Is_NaN (A) or else Is_NaN (B) then
         return Bad ("a", "must not be NaN");
      elsif A < B then
         return Bad ("b", "must not be above a");
      elsif A = B then
         return
           (if A = Infinity
            then Bad ("a", "a = b = +infinity has no value")
            else R.Success (-Infinity));
      elsif B = -Infinity then
         return R.Success (A);
      end if;
      D := Log1m_Exp (B - A);
      return (if D.Ok then R.Success (A + D.Value) else D);
   end Log_Sub_Exp;

   function Log_Sum_Exp (Xs : Real_Array) return Real is
      M    : Real := -Infinity;
      At_I : Natural := 0;
      Rest : Real := 0.0;
   begin
      for I in Xs'Range loop
         if Is_NaN (Xs (I)) then
            return Not_A_Number;
         elsif Xs (I) > M then
            M := Xs (I);
            At_I := I;
         end if;
      end loop;
      if not Finite (M) then
         return M;
      end if;
      for I in Xs'Range loop
         if I /= At_I then
            Rest := Rest + Math.Exp (Xs (I) - M);
         end if;
      end loop;
      return M + Ln_1p (Rest);
   end Log_Sum_Exp;

   function Log_Sum_Exp_Weighted
     (Xs, Weights : Real_Array) return Weighted_Results.Result
   is
      M    : Real := -Infinity;
      S    : Real := 0.0;
      Sign : Real;
      Zero : constant Weighted_Results.Result :=
        (Ok => True, Value => (Log => -Infinity, Sign => 0.0));
   begin
      if Xs'Length /= Weights'Length then
         return
           (Ok      => False,
            Failure =>
              Invalid_Input_Error ("weights", "must have the length of xs"));
      end if;
      for K in 0 .. Xs'Length - 1 loop
         declare
            X : constant Real := Xs (Xs'First + K);
            W : constant Real := Weights (Weights'First + K);
         begin
            if Is_NaN (X) or else Is_NaN (W) then
               return
                 (Ok      => False,
                  Failure => Invalid_Input_Error ("xs", "must not be NaN"));
            elsif W /= 0.0 and then X > M then
               M := X;
            end if;
         end;
      end loop;
      if M = -Infinity then
         return Zero;
      end if;
      for K in 0 .. Xs'Length - 1 loop
         declare
            X : constant Real := Xs (Xs'First + K);
            W : constant Real := Weights (Weights'First + K);
         begin
            if M = Infinity then
               if X = M then
                  S := S + W;
               end if;
            else
               S := S + W * Math.Exp (X - M);
            end if;
         end;
      end loop;
      if S > 0.0 then
         Sign := 1.0;
      elsif S < 0.0 then
         Sign := -1.0;
      else
         return Zero;
      end if;
      if M = Infinity then
         return (Ok => True, Value => (Log => M, Sign => Sign));
      end if;
      return
        (Ok => True, Value => (Log => M + Math.Log (abs S), Sign => Sign));
   end Log_Sum_Exp_Weighted;

   function Logit (P : Real) return R.Result is
   begin
      if Is_NaN (P) or else P < 0.0 or else P > 1.0 then
         return Bad ("p", "must be in [0, 1]");
      elsif P = 0.0 then
         return R.Success (-Infinity);
      elsif P = 1.0 then
         return R.Success (Infinity);
      elsif P >= 0.25 and then P <= 0.75 then
         return R.Success (Ln_1p ((P + P - 1.0) / (1.0 - P)));
      end if;
      return R.Success (Math.Log (P / (1.0 - P)));
   end Logit;

   function Expit (X : Real) return Real is
   begin
      if X >= 0.0 then
         return 1.0 / (1.0 + Math.Exp (-X));
      end if;
      declare
         E : constant Real := Math.Exp (X);
      begin
         return E / (1.0 + E);
      end;
   end Expit;

   function Log_Expit (X : Real) return Real
   is (-Log1p_Exp (-X));

   function Xlogy (X, Y : Real) return Real is
   begin
      if Is_NaN (X) or else Is_NaN (Y) then
         return Not_A_Number;
      elsif X = 0.0 then
         return 0.0;
      end if;
      return
        X * Real (Ada.Numerics.Long_Elementary_Functions.Log (Long_Float (Y)));
   end Xlogy;

   function Xlog1py (X, Y : Real) return Real is
   begin
      if Is_NaN (X) or else Is_NaN (Y) then
         return Not_A_Number;
      elsif X = 0.0 then
         return 0.0;
      end if;
      return X * Ln_1p (Y);
   end Xlog1py;

   function Log_Of (X : Real) return Real
   is (Real (Ada.Numerics.Long_Elementary_Functions.Log (Long_Float (X))));
   --  ln of a positive value; Y = +infinity and 0 are handled by the callers.

   function Entr (X : Real) return Real is
   begin
      if Is_NaN (X) then
         return Not_A_Number;
      elsif X > 0.0 then
         return -(X * Log_Of (X));
      elsif X = 0.0 then
         return 0.0;
      end if;
      return -Infinity;
   end Entr;

   function Rel_Entr (X, Y : Real) return Real is
      Q, L : Real;
   begin
      if Is_NaN (X) or else Is_NaN (Y) then
         return Not_A_Number;
      elsif X > 0.0 and then Y > 0.0 then
         Q := X / Y;
         if Q > 0.5 and then Q < 2.0 then
            L := Ln_1p ((X - Y) / Y);
         elsif Finite (Q) and then Q > Real'Model_Small then
            L := Log_Of (Q);
         else
            L := Log_Of (X) - Log_Of (Y);
         end if;
         return X * L;
      elsif X = 0.0 and then Y >= 0.0 then
         return 0.0;
      end if;
      return Infinity;
   end Rel_Entr;

   function Sinc (X : Real) return Real is
   begin
      if X = 0.0 then
         return 1.0;
      elsif Is_NaN (X) then
         return X;
      elsif not Finite (X) then
         return 0.0;
      end if;
      return Sin (X) / X;
   end Sinc;

   function Sinc_Pi (X : Real) return Real is
      Pi       : constant Real := Real (Ada.Numerics.Pi);
      Rd, A, T : Real;
   begin
      if X = 0.0 then
         return 1.0;
      elsif Is_NaN (X) then
         return X;
      elsif not Finite (X) then
         return 0.0;
      end if;
      Rd := X - 2.0 * Real (C_Round (Long_Float (X / 2.0)));
      A := abs Rd;
      if A = 0.0 or else A = 1.0 then
         return 0.0;
      end if;
      T := Rd;
      if A > 0.5 then
         T := Real'Copy_Sign (1.0 - A, Rd);
      end if;
      return Sin (Pi * T) / (Pi * X);
   end Sinc_Pi;

   function Cosm1 (X : Real) return Real is
      S : constant Real := Sin (X * 0.5);
   begin
      return -(2.0 * S * S);
   end Cosm1;

   function Exprel (X : Real) return Real is
      Big : constant Real := (if Real'Digits > 10 then 700.0 else 80.0);
      H   : Real;
   begin
      if X = 0.0 then
         return 1.0;
      elsif Is_NaN (X) then
         return X;
      elsif X = Infinity then
         return X;
      elsif X > Big then
         H := Math.Exp (X * 0.5);
         return H / X * H;
      end if;
      return Exp_M1 (X) / X;
   end Exprel;

   function Powm1 (X, Y : Real) return R.Result is
      L : Real;
   begin
      if Is_NaN (X) or else Is_NaN (Y) then
         return Bad ("x", "must not be NaN");
      elsif Y = 0.0 or else X = 1.0 then
         return R.Success (0.0);
      elsif X < 0.0 then
         if Finite (Y) and then Y = Real (C_Floor (Long_Float (Y))) then
            return
              R.Success (Real (C_Pow (Long_Float (X), Long_Float (Y))) - 1.0);
         end if;
         return Bad ("x", "must not be negative unless y is a whole number");
      end if;
      if X > 0.0 and then Finite (X) and then Finite (Y) then
         L := Y * Log_Of (X);
         if abs L < 0.5 then
            return R.Success (Exp_M1 (L));
         end if;
      end if;
      return R.Success (Real (C_Pow (Long_Float (X), Long_Float (Y))) - 1.0);
   end Powm1;

   function Sqrt1pm1 (X : Real) return R.Result is
   begin
      if Is_NaN (X) or else X < -1.0 then
         return Bad ("x", "must be at least -1");
      elsif X = Infinity then
         return R.Success (X);
      end if;
      return R.Success (X / (Math.Sqrt (1.0 + X) + 1.0));
   end Sqrt1pm1;

   function Log1pmx (X : Real) return R.Result is
      Ax, Stop, P, Acc : Real;
      N                : Natural := 0;
      K                : Natural;
   begin
      if Is_NaN (X) or else X <= -1.0 then
         return Bad ("x", "must be above -1");
      elsif X = Infinity then
         return R.Success (-X);
      elsif abs X < 0.5 then
         Ax := abs X;
         Stop := Real'Epsilon * 0.01;
         P := Ax;
         while P > Stop and then N < 200 loop
            P := P * Ax;
            N := N + 1;
         end loop;
         Acc := 0.0;
         K := N + 2;
         while K >= 2 loop
            Acc := 1.0 / Real (K) - X * Acc;
            K := K - 1;
         end loop;
         return R.Success (-(X * X * Acc));
      end if;
      return R.Success (Ln_1p (X) - X);
   end Log1pmx;

   function Hypot3 (X, Y, Z : Real) return Real is
      A : constant Real := abs X;
      B : constant Real := abs Y;
      C : constant Real := abs Z;
      M : Real;
   begin
      if A = Infinity or else B = Infinity or else C = Infinity then
         return Infinity;
      elsif Is_NaN (A) or else Is_NaN (B) or else Is_NaN (C) then
         return Not_A_Number;
      end if;
      M := Real'Max (Real'Max (A, B), C);
      if M = 0.0 then
         return 0.0;
      elsif M < Math.Sqrt (Real'Last) / 4.0
        and then M > Math.Sqrt (Real'Model_Small) * 4.0 / Real'Epsilon
      then
         return Math.Sqrt (A * A + B * B + C * C);
      end if;
      return
        M
        * Math.Sqrt
            ((A / M) * (A / M) + (B / M) * (B / M) + (C / M) * (C / M));
   end Hypot3;

end Ricemath_Special.Stable;
