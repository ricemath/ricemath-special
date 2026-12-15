with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Special.Gamma_Ratio
  with SPARK_Mode => Off
is

   use type Real;

   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);

   function Exp_Ln_Gamma_Ratio (A, B : Real) return Real;
   --  Gamma(a) / Gamma(b) through logarithms.

   function Check_Pochhammer (X, N : Real) return R.Result;
   --  A success when x > 0 and n >= 0, both finite.

   function Check_Binomial (N, K : Real) return R.Result;
   --  A success inside the domain n > -1, k > -1, n - k > -1.

   function Exp_Ln_Gamma_Ratio (A, B : Real) return Real is
   begin
      if A < G.XS or else B < G.XS then
         return Math.Exp (G.Ln_Gamma_Core (A) - G.Ln_Gamma_Core (B));
      elsif A >= B then
         return Math.Exp (G.Ln_Gamma_Difference (B, A - B));
      end if;
      return Math.Exp (-G.Ln_Gamma_Difference (A, B - A));
   end Exp_Ln_Gamma_Ratio;

   function Gamma_Ratio (A, B : Real) return R.Result is
      Limit : constant Real := G.Gamma_Limit - 2.0;
   begin
      if not G.Check_Positive ("a", A) then
         return G.Bad_Positive ("a");
      elsif not G.Check_Positive ("b", B) then
         return G.Bad_Positive ("b");
      elsif A < Limit and then B < Limit then
         return G.Value (G.Gamma_Core (A) / G.Gamma_Core (B));
      end if;
      return G.Value (Exp_Ln_Gamma_Ratio (A, B));
   end Gamma_Ratio;

   function Check_Pochhammer (X, N : Real) return R.Result is
   begin
      if not G.Check_Positive ("x", X) then
         return G.Bad_Positive ("x");
      elsif not (abs N <= Real'Last and then N >= 0.0) then
         return
           R.Fail
             (Invalid_Input_Error ("n", "must be finite and at least 0"));
      end if;
      return R.Success (0.0);
   end Check_Pochhammer;

   function Pochhammer (X, N : Real) return R.Result is
      Bad : constant R.Result := Check_Pochhammer (X, N);
   begin
      if not Bad.Ok then
         return Bad;
      elsif N = 0.0 then
         return G.Value (1.0);
      end if;
      declare
         K : constant Natural := G.Shift (X);
         W : constant Real := X + N;
         P : Real := 1.0;
      begin
         for I in 1 .. K - 1 loop
            P := P * ((X + Real (I)) / (W + Real (I)));
         end loop;
         declare
            Y : constant Real := X + Real (K);
            V : constant Real := P * Math.Exp (G.Ln_Gamma_Difference (Y, N));
         begin
            return G.Value (if K > 0 then V * (X / W) else V);
         end;
      end;
   end Pochhammer;

   function Ln_Pochhammer (X, N : Real) return R.Result is
      Bad : constant R.Result := Check_Pochhammer (X, N);
   begin
      if not Bad.Ok then
         return Bad;
      elsif N = 0.0 then
         return R.Success (0.0);
      end if;
      declare
         K   : constant Natural := G.Shift (X);
         Sum : Real := G.Ln_Gamma_Difference (X + Real (K), N);
      begin
         for I in 0 .. K - 1 loop
            declare
               Base  : constant Real := X + Real (I);
               Ratio : constant Real := N / Base;
            begin
               Sum :=
                 Sum
                 - (if abs Ratio <= Real'Last
                    then G.Ln_1p (Ratio)
                    else Math.Log (Base + N) - Math.Log (Base));
            end;
         end loop;
         return G.Value (Sum);
      end;
   end Ln_Pochhammer;

   function Check_Binomial (N, K : Real) return R.Result is
      Text : constant String := "requires n > -1, k > -1 and n - k > -1";
   begin
      if not (abs N <= Real'Last) then
         return R.Fail (Invalid_Input_Error ("n", "must be finite"));
      elsif not (abs K <= Real'Last) then
         return R.Fail (Invalid_Input_Error ("k", "must be finite"));
      elsif N <= -1.0 then
         return R.Fail (Invalid_Input_Error ("n", Text));
      elsif K <= -1.0 or else N - K <= -1.0 then
         return R.Fail (Invalid_Input_Error ("k", Text));
      end if;
      return R.Success (0.0);
   end Check_Binomial;

   function Ln_Binomial (N, K : Real) return R.Result is
      Bad : constant R.Result := Check_Binomial (N, K);
   begin
      if not Bad.Ok then
         return Bad;
      elsif K = 0.0 or else K = N then
         return R.Success (0.0);
      end if;
      declare
         L : constant R.Result := Bf.Ln_Beta (N - K + 1.0, K + 1.0);
      begin
         if not L.Ok then
            return L;
         end if;
         return G.Value (-Math.Log (N + 1.0) - L.Value);
      end;
   end Ln_Binomial;

   function Binomial (N, K : Real) return R.Result is
      Bad : constant R.Result := Check_Binomial (N, K);
   begin
      if not Bad.Ok then
         return Bad;
      elsif K = 0.0 or else K = N then
         return R.Success (1.0);
      end if;
      declare
         T      : constant R.Result := Bf.Beta (N - K + 1.0, K + 1.0);
         Result : Real;
      begin
         if not T.Ok then
            return T;
         elsif T.Value = 0.0 then
            declare
               L : constant R.Result := Ln_Binomial (N, K);
            begin
               if not L.Ok then
                  return L;
               end if;
               Result := Math.Exp (L.Value);
            end;
         else
            Result := 1.0 / ((N + 1.0) * T.Value);
         end if;
         if N >= 0.0
           and then N <= 30.0
           and then N = Real'Floor (N)
           and then K = Real'Floor (K)
         then
            Result := Real'Rounding (Result);
         end if;
         return G.Value (Result);
      end;
   end Binomial;

end Ricemath_Special.Gamma_Ratio;
