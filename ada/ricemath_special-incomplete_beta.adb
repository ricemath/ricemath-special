with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Special.Cf;

package body Ricemath_Special.Incomplete_Beta
  with SPARK_Mode => Off
is

   use type Real;

   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);

   package C is new Ricemath_Special.Cf (Real);

   type Parts (Ok : Boolean := False) is record
      case Ok is
         when True =>
            V    : Real := 0.0;
            Swap : Boolean := False;

         when False =>
            Failure : Error;
      end case;
   end record;

   Domain : constant String :=
     "must be finite and inside the domain of the function";

   function Finite (X : Real) return Boolean
   is (abs X <= Real'Last);

   function Bad (Name, Reason : String) return R.Result
   is (R.Fail (Invalid_Input_Error (Name, Reason)));

   function In_Range (X, Lo, Hi : Real) return Boolean
   is (Finite (X) and then X >= Lo and then X <= Hi);

   function Non_Negative (X : Real) return Boolean
   is (Finite (X) and then X >= 0.0);
   function Cf_Value (P, Q, Y : Real) return C.R.Result;
   --  The continued fraction of the Rust function with its term rule.

   function Check_Inputs (A, B, X : Real) return R.Result;
   --  Invalid_Input "a", "b", "x" in that order, else a success.

   function Beta_Inc_Parts (A, B, X : Real) return Parts;
   --  The prefactor over the fraction and the swap flag.

   function Cf_Value (P, Q, Y : Real) return C.R.Result is
      function Term (J : Positive) return C.Pair is
      function Term (J : Positive) return C.Pair is
         M       : constant Real := Real (J / 2);
         Twice_M : constant Real := 2.0 * M;
      begin
         if J mod 2 = 1 then
            return
              (A =>
                 -(P + M)
                 * (P + Q + M)
                 * Y
                 / ((P + Twice_M) * (P + Twice_M + 1.0)),
               B => 1.0);
         end if;
         return
           (A => M * (Q - M) * Y / ((P + Twice_M - 1.0) * (P + Twice_M)),
            B => 1.0);
      end Term;
   begin
      return C.Continued_Fraction (1.0, Term'Access, 200_000);
   end Cf_Value;

   function Check_Inputs (A, B, X : Real) return R.Result is
   begin
      if not G.Check_Positive ("a", A) then
         return G.Bad_Positive ("a");
      elsif not G.Check_Positive ("b", B) then
         return G.Bad_Positive ("b");
      elsif not In_Range (X, 0.0, 1.0) then
         return Bad ("x", Domain);
      end if;
      return R.Success (0.0);
   end Check_Inputs;

   function Beta_Inc_Parts (A, B, X : Real) return Parts is
      Bad_In : constant R.Result := Check_Inputs (A, B, X);
   begin
      if not Bad_In.Ok then
         return (Ok => False, Failure => Bad_In.Failure);
      elsif X = 0.0 then
         return (Ok => True, V => 0.0, Swap => False);
      elsif X = 1.0 then
         return (Ok => True, V => 0.0, Swap => True);
      elsif A = B and then X = 0.5 then
         --  Symmetry fixes this value exactly.
         return (Ok => True, V => 0.5, Swap => False);
      end if;
      declare
         Lnb  : constant Real :=
           G.Ln_Gamma_Core (A) + G.Ln_Gamma_Core (B) - G.Ln_Gamma_Core (A + B);
         Swap : constant Boolean := X >= (A + 1.0) / (A + B + 2.0);
         Pre  : constant Real :=
           (if Swap
            then
              Math.Exp
                (B * G.Ln_1p (-X) + A * Math.Log (X) - Lnb - Math.Log (B))
            else
              Math.Exp
                (A * Math.Log (X) + B * G.Ln_1p (-X) - Lnb - Math.Log (A)));
         F    : constant C.R.Result :=
           (if Swap then Cf_Value (B, A, 1.0 - X) else Cf_Value (A, B, X));
      begin
         if not F.Ok then
            return (Ok => False, Failure => F.Failure);
         end if;
         return (Ok => True, V => Pre / F.Value, Swap => Swap);
      end;
   end Beta_Inc_Parts;

   function Beta_Inc (A, B, X : Real) return R.Result is
      P : constant Parts := Beta_Inc_Parts (A, B, X);
   begin
      if not P.Ok then
         return R.Fail (P.Failure);
      end if;
      return G.Value (if P.Swap then 1.0 - P.V else P.V);
   end Beta_Inc;

   function Beta_Inc_C (A, B, X : Real) return R.Result is
      P : constant Parts := Beta_Inc_Parts (A, B, X);
   begin
      if not P.Ok then
         return R.Fail (P.Failure);
      end if;
      return G.Value (if P.Swap then P.V else 1.0 - P.V);
   end Beta_Inc_C;

   function Student_T_Cdf (Df, T : Real) return R.Result is
      S : Real;
      H : R.Result;
      Q : Real;
   begin
      if not G.Check_Positive ("df", Df) then
         return G.Bad_Positive ("df");
      elsif not Finite (T) then
         return Bad ("t", "must be finite");
      end if;
      S := abs T / Math.Sqrt (Df);
      if S < 1.0 then
         Q := S * S;
         H := Beta_Inc_C (0.5, Df / 2.0, Q / (1.0 + Q));
      else
         Q := (1.0 / S) * (1.0 / S);
         H := Beta_Inc (Df / 2.0, 0.5, Q / (1.0 + Q));
      end if;
      if not H.Ok then
         return H;
      end if;
      return
        R.Success (if T <= 0.0 then H.Value / 2.0 else 1.0 - H.Value / 2.0);
   end Student_T_Cdf;

   function F_Coordinate (D1, D2, X : Real) return Coordinate is
      Z : Real;
   begin
      if not G.Check_Positive ("d1", D1) then
         return (Ok => False, Failure => G.Bad_Positive ("d1").Failure);
      elsif not G.Check_Positive ("d2", D2) then
         return (Ok => False, Failure => G.Bad_Positive ("d2").Failure);
      elsif not Non_Negative (X) then
         return
           (Ok      => False,
            Failure =>
              Invalid_Input_Error ("x", "must be finite and at least 0"));
      end if;
      Z := (if X <= 1.0 then (D1 * X) / D2 else D1 / (D2 / X));
      if X > 0.0 and then (Z = 0.0 or else not Finite (Z)) then
         Z := Math.Exp (Math.Log (D1) + Math.Log (X) - Math.Log (D2));
      end if;
      if Z > 1.0 then
         Z := 1.0 / Z;
         return
           (Ok   => True,
            A    => D1 / 2.0,
            B    => D2 / 2.0,
            Z    => Z / (1.0 + Z),
            Swap => True);
      end if;
      return
        (Ok   => True,
         A    => D1 / 2.0,
         B    => D2 / 2.0,
         Z    => Z / (1.0 + Z),
         Swap => False);
   end F_Coordinate;

   function F_Cdf (D1, D2, X : Real) return R.Result is
      K : constant Coordinate := F_Coordinate (D1, D2, X);
   begin
      if not K.Ok then
         return R.Fail (K.Failure);
      end if;
      return
        (if K.Swap
         then Beta_Inc_C (K.B, K.A, K.Z)
         else Beta_Inc (K.A, K.B, K.Z));
   end F_Cdf;

   function F_Sf (D1, D2, X : Real) return R.Result is
      K : constant Coordinate := F_Coordinate (D1, D2, X);
   begin
      if not K.Ok then
         return R.Fail (K.Failure);
      end if;
      return
        (if K.Swap
         then Beta_Inc (K.B, K.A, K.Z)
         else Beta_Inc_C (K.A, K.B, K.Z));
   end F_Sf;

   function Binomial_Cdf (K, N, P : Real) return R.Result is
   begin
      if not Finite (K) then
         return Bad ("k", "must be finite");
      elsif K /= Real'Floor (K) then
         return Bad ("k", Domain);
      elsif not Non_Negative (N) then
         return Bad ("n", "must be finite and at least 0");
      elsif N /= Real'Floor (N) then
         return Bad ("n", Domain);
      elsif not In_Range (P, 0.0, 1.0) then
         return Bad ("p", Domain);
      elsif K < 0.0 then
         return R.Success (0.0);
      elsif K >= N then
         return R.Success (1.0);
      end if;
      return Beta_Inc_C (K + 1.0, N - K, P);
   end Binomial_Cdf;

end Ricemath_Special.Incomplete_Beta;
