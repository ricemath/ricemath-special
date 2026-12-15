with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Special.Cf;

package body Ricemath_Special.Incomplete_Gamma
  with SPARK_Mode => Off
is

   use type Real;

   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);

   package C is new Ricemath_Special.Cf (Real);

   Euler_Gamma : constant Long_Float := 0.577_215_664_901_532_9;

   function Fail (E : Error) return Tails;
   function Non_Negative (X : Real) return Boolean;
   function Bad_X return Error;
   function Cf_Tail (A, X : Real) return Tails;
   function Series_Tail (A, X : Real) return Tails;
   function Small_A_Tail (A, X : Real) return Tails;
   function Expint_Series (N : Positive; X : Real) return R.Result;
   function Expint_Fraction (N : Positive; X : Real) return R.Result;

   function Fail (E : Error) return Tails
   is ((Ok => False, Failure => E));

   function Exp_M1 (X : Real) return Real is
      U : constant Real := Math.Exp (X);
   begin
      --  The Goldberg form: the rounding of exp(x) cancels in the quotient.
      if U = 1.0 then
         return X;
      elsif U - 1.0 = -1.0 then
         return -1.0;
      end if;
      return (U - 1.0) * X / Math.Log (U);
   end Exp_M1;

   function Non_Negative (X : Real) return Boolean
   is (abs X <= Real'Last and then X >= 0.0);

   function Bad_X return Error
   is (Invalid_Input_Error ("x", "must be finite and at least 0"));

   function Cf_Tail (A, X : Real) return Tails is
      Pre : constant Real :=
        Math.Exp (A * Math.Log (X) - X - G.Ln_Gamma_Core (A));

      function Term (J : Positive) return C.Pair;

      function Term (J : Positive) return C.Pair is
         Jr : constant Real := Real (J);
      begin
         return (A => -Jr * (Jr - A), B => X + 2.0 * Jr + 1.0 - A);
      end Term;

      F : constant C.R.Result :=
        C.Continued_Fraction (X + 1.0 - A, Term'Access, 200_000);
   begin
      if not F.Ok then
         return Fail (F.Failure);
      end if;
      return (Ok => True, P => 1.0 - Pre / F.Value, Q => Pre / F.Value);
   end Cf_Tail;

   function Series_Tail (A, X : Real) return Tails is
      Pre : constant Real :=
        Math.Exp (A * Math.Log (X) - X - G.Ln_Gamma_Core (A + 1.0));
      S   : Real := 1.0;
      T   : Real := 1.0;
   begin
      for N in 1 .. 200_000 loop
         T := T * X / (A + Real (N));
         S := S + T;
         if T <= S * Real'Epsilon / 4.0 then
            return (Ok => True, P => Pre * S, Q => 1.0 - Pre * S);
         end if;
      end loop;
      return
        Fail
          (No_Convergence_Error
             ("the incomplete gamma power series reached its term limit"));
   end Series_Tail;

   function Small_A_Tail (A, X : Real) return Tails is
      E  : constant Real := A * Math.Log (X) - G.Ln_Gamma_1p (A);
      U  : constant Real := Math.Exp (E);
      Rs : Real := 0.0;
      T  : Real := 1.0;
   begin
      for N in 1 .. 200_000 loop
         T := -T * X / Real (N);
         declare
            Term : constant Real := T / (A + Real (N));
         begin
            Rs := Rs + Term;
            if abs Term <= abs Rs * Real'Epsilon / 4.0 then
               return
                 (Ok => True,
                  P  => U * (1.0 + A * Rs),
                  Q  => -Exp_M1 (E) - U * A * Rs);
            end if;
         end;
      end loop;
      return
        Fail
          (No_Convergence_Error
             ("the incomplete gamma small-a series reached its term limit"));
   end Small_A_Tail;

   function Gamma_Pq (A, X : Real) return Tails is
   begin
      if not G.Check_Positive ("a", A) then
         return Fail (G.Bad_Positive ("a").Failure);
      elsif not Non_Negative (X) or else Real'Copy_Sign (1.0, X) < 0.0 then
         --  A tiny negative f32 input rounds to -0 and is outside the domain.
         return Fail (Bad_X);
      elsif X = 0.0 then
         return (Ok => True, P => 0.0, Q => 1.0);
      end if;
      declare
         T : constant Tails :=
           (if X >= A + 1.0
            then Cf_Tail (A, X)
            elsif A >= 1.0
            then Series_Tail (A, X)
            else Small_A_Tail (A, X));
      begin
         if not T.Ok then
            return T;
         end if;
         declare
            Vp : constant R.Result := G.Value (T.P);
            Vq : constant R.Result := G.Value (T.Q);
         begin
            if not Vp.Ok then
               return Fail (Vp.Failure);
            elsif not Vq.Ok then
               return Fail (Vq.Failure);
            end if;
            return T;
         end;
      end;
   end Gamma_Pq;

   function Gamma_P (A, X : Real) return R.Result is
      T : constant Tails := Gamma_Pq (A, X);
   begin
      return (if T.Ok then R.Success (T.P) else R.Fail (T.Failure));
   end Gamma_P;

   function Gamma_Q (A, X : Real) return R.Result is
      T : constant Tails := Gamma_Pq (A, X);
   begin
      return (if T.Ok then R.Success (T.Q) else R.Fail (T.Failure));
   end Gamma_Q;

   function Expint_Series (N : Positive; X : Real) return R.Result is
      Order : constant Real := Real (N - 1);
      Psi   : Real := -Real (Euler_Gamma);
      Lead  : Real := 1.0;
      Sum   : Real := 0.0;
      Power : Real := 1.0;
   begin
      for M in 1 .. N - 1 loop
         Psi := Psi + 1.0 / Real (M);
         Lead := Lead * (-X / Real (M));
      end loop;
      for K in 0 .. 199 loop
         if K > 0 then
            Power := Power * (-X / Real (K));
         end if;
         if K /= N - 1 then
            declare
               Term : constant Real := Power / (Real (K) - Order);
            begin
               Sum := Sum + Term;
               if abs Term <= Real'Epsilon * abs Sum then
                  return R.Success (Lead * (Psi - Math.Log (X)) - Sum);
               end if;
            end;
         end if;
      end loop;
      return
        R.Fail
          (No_Convergence_Error
             ("the exponential integral series reached its term limit"));
   end Expint_Series;

   function Expint_Fraction (N : Positive; X : Real) return R.Result is
      Order : constant Real := Real (N);

      function Term (J : Positive) return C.Pair;

      function Term (J : Positive) return C.Pair is
         Jr : constant Real := Real (J);
      begin
         return (A => -Jr * (Order + Jr - 1.0), B => X + Order + 2.0 * Jr);
      end Term;

      F : constant C.R.Result :=
        C.Continued_Fraction (X + Order, Term'Access, 200_000);
   begin
      return
        (if F.Ok
         then R.Success (Math.Exp (-X) / F.Value)
         else R.Fail (F.Failure));
   end Expint_Fraction;

   function Expint_En (N : Natural; X : Real) return R.Result is
   begin
      if N > 1000 then
         return R.Fail (Invalid_Input_Error ("n", "must be at most 1000"));
      elsif not Non_Negative (X) then
         return R.Fail (Bad_X);
      elsif X = 0.0 then
         return
           (if N <= 1
            then
              R.Fail
                (No_Value_Error ("the argument is a pole of the function"))
            else R.Success (1.0 / Real (N - 1)));
      end if;
      declare
         V : constant R.Result :=
           (if N = 0
            then R.Success (Math.Exp (-X) / X)
            elsif X <= 1.0
            then Expint_Series (N, X)
            else Expint_Fraction (N, X));
      begin
         return (if V.Ok then G.Value (V.Value) else V);
      end;
   end Expint_En;

   function Expint_E1 (X : Real) return R.Result
   is (Expint_En (1, X));

end Ricemath_Special.Incomplete_Gamma;
