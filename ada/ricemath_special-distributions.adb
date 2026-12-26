with Ada.Numerics;
with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Special.Beta_Inc_Inv;
with Ricemath_Special.Gamma;
with Ricemath_Special.Gamma_Inv;
with Ricemath_Special.Incomplete_Beta;
with Ricemath_Special.Incomplete_Gamma;

package body Ricemath_Special.Distributions
  with SPARK_Mode => Off
is

   package G is new Ricemath_Special.Gamma (Real);
   package Ig is new Ricemath_Special.Incomplete_Gamma (G);
   package Gi is new Ricemath_Special.Gamma_Inv (Real);
   package Ib is new Ricemath_Special.Incomplete_Beta (G);
   package Bi is new Ricemath_Special.Beta_Inc_Inv (G, Ib);
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);

   Half : constant Real := 0.5;

   function Finite (X : Real) return Boolean
   is (abs X <= Real'Last);

   function Bad (Name, Reason : String) return R.Result
   is (R.Fail (Invalid_Input_Error (Name, Reason)));

   function Conv (Item : G.R.Result) return R.Result
   is (if Item.Ok then R.Success (Item.Value) else R.Fail (Item.Failure));

   function Positive (Name : String; V : Real) return R.Result
   is (if Finite (V) and then V > 0.0
       then R.Success (0.0)
       else Bad (Name, "must be finite and greater than 0"));

   function Non_Negative (Name : String; V : Real) return R.Result
   is (if Finite (V) and then V >= 0.0
       then R.Success (0.0)
       else Bad (Name, "must be finite and at least 0"));

   function In_Range (Name : String; V, Lo, Hi : Real) return R.Result
   is (if Finite (V) and then V >= Lo and then V <= Hi
       then R.Success (0.0)
       else
         Bad (Name, "must be finite and inside the domain of the function"));

   function Whole (Name : String; V : Real) return R.Result
   is (if not (Finite (V) and then V >= 0.0)
       then Bad (Name, "must be finite and at least 0")
       elsif Real'Floor (V) /= V
       then Bad (Name, "must be finite and inside the domain of the function")
       else R.Success (0.0));

   function Scaled (Item : Gi.R.Result; By : Real) return R.Result;
   --  The value times by, or the error; No_Value when not finite.

   function Scaled (Item : Gi.R.Result; By : Real) return R.Result is
   begin
      if not Item.Ok then
         return R.Fail (Item.Failure);
      end if;
      declare
         V : constant Real := Item.Value * By;
      begin
         if Finite (V) then
            return R.Success (V);
         end if;
         return
           R.Fail
             (No_Value_Error ("the result is not a finite value of the type"));
      end;
   end Scaled;

   function Chi2_Cdf (X, K : Real) return R.Result is
      C1 : constant R.Result := Positive ("k", K);
      C2 : constant R.Result := Non_Negative ("x", X);
   begin
      if not C1.Ok then
         return C1;
      elsif not C2.Ok then
         return C2;
      end if;
      return Conv (Ig.Gamma_P (K / 2.0, X / 2.0));
   end Chi2_Cdf;

   function Chi2_Sf (X, K : Real) return R.Result is
      C1 : constant R.Result := Positive ("k", K);
      C2 : constant R.Result := Non_Negative ("x", X);
   begin
      if not C1.Ok then
         return C1;
      elsif not C2.Ok then
         return C2;
      end if;
      return Conv (Ig.Gamma_Q (K / 2.0, X / 2.0));
   end Chi2_Sf;

   function Chi_Square_Quantile (P, K : Real) return R.Result is
      C1 : constant R.Result := Positive ("k", K);
      C2 : constant R.Result := In_Range ("p", P, 0.0, 1.0);
   begin
      if not C1.Ok then
         return C1;
      elsif not C2.Ok then
         return C2;
      end if;
      return Scaled (Gi.Gamma_P_Inv (K / 2.0, P), 2.0);
   end Chi_Square_Quantile;

   function Chi_Square_Quantile_Upper (Q, K : Real) return R.Result is
      C1 : constant R.Result := Positive ("k", K);
      C2 : constant R.Result := In_Range ("q", Q, 0.0, 1.0);
   begin
      if not C1.Ok then
         return C1;
      elsif not C2.Ok then
         return C2;
      end if;
      return Scaled (Gi.Gamma_Q_Inv (K / 2.0, Q), 2.0);
   end Chi_Square_Quantile_Upper;

   function Gamma_Args (Shape, Scale : Real) return R.Result;
   --  Invalid_Input "shape", then "scale".

   function Gamma_Args (Shape, Scale : Real) return R.Result is
      C1 : constant R.Result := Positive ("shape", Shape);
   begin
      return (if C1.Ok then Positive ("scale", Scale) else C1);
   end Gamma_Args;

   function Gamma_Dist_Cdf (X, Shape, Scale : Real) return R.Result is
      C1 : constant R.Result := Gamma_Args (Shape, Scale);
      C2 : constant R.Result := Non_Negative ("x", X);
   begin
      if not C1.Ok then
         return C1;
      elsif not C2.Ok then
         return C2;
      end if;
      return Conv (Ig.Gamma_P (Shape, X / Scale));
   end Gamma_Dist_Cdf;

   function Gamma_Dist_Sf (X, Shape, Scale : Real) return R.Result is
      C1 : constant R.Result := Gamma_Args (Shape, Scale);
      C2 : constant R.Result := Non_Negative ("x", X);
   begin
      if not C1.Ok then
         return C1;
      elsif not C2.Ok then
         return C2;
      end if;
      return Conv (Ig.Gamma_Q (Shape, X / Scale));
   end Gamma_Dist_Sf;

   function Gamma_Dist_Quantile (P, Shape, Scale : Real) return R.Result is
      C1 : constant R.Result := Gamma_Args (Shape, Scale);
      C2 : constant R.Result := In_Range ("p", P, 0.0, 1.0);
   begin
      if not C1.Ok then
         return C1;
      elsif not C2.Ok then
         return C2;
      end if;
      return Scaled (Gi.Gamma_P_Inv (Shape, P), Scale);
   end Gamma_Dist_Quantile;

   function Poisson_Cdf (K, Mean : Real) return R.Result is
      C1 : constant R.Result := Whole ("k", K);
      C2 : constant R.Result := Non_Negative ("mean", Mean);
   begin
      if not C1.Ok then
         return C1;
      elsif not C2.Ok then
         return C2;
      end if;
      return Conv (Ig.Gamma_Q (K + 1.0, Mean));
   end Poisson_Cdf;

   function Poisson_Sf (K, Mean : Real) return R.Result is
      C1 : constant R.Result := Whole ("k", K);
      C2 : constant R.Result := Non_Negative ("mean", Mean);
   begin
      if not C1.Ok then
         return C1;
      elsif not C2.Ok then
         return C2;
      end if;
      return Conv (Ig.Gamma_P (K + 1.0, Mean));
   end Poisson_Sf;

   function Student_T_Sf (T, Df : Real) return R.Result is
      C1 : constant R.Result := Positive ("df", Df);
   begin
      if not C1.Ok then
         return C1;
      elsif not Finite (T) then
         return Bad ("t", "must be finite");
      end if;
      return Conv (Ib.Student_T_Cdf (Df, -T));
   end Student_T_Sf;

   function Student_T_Ppf (P, Df : Real) return R.Result is
      C1 : constant R.Result := Positive ("df", Df);
      C2 : constant R.Result := In_Range ("p", P, 0.0, 1.0);
   begin
      if not C1.Ok then
         return C1;
      elsif not C2.Ok then
         return C2;
      elsif P = 0.0 or else P = 1.0 then
         return
           R.Fail
             (No_Value_Error ("the quantile is infinite at p = 0 and p = 1"));
      elsif P = Half then
         return R.Success (0.0);
      end if;
      declare
         Upper : constant Boolean := P > Half;
         S     : constant Real := (if Upper then 1.0 - P else P);
         Two_S : constant Real := 2.0 * S;
         Pi    : constant Real := Real (Ada.Numerics.Pi);
         T     : Real;
      begin
         if Df = 1.0 then
            T := Math.Cos (Pi * S) / Math.Sin (Pi * S);
         elsif Df = 2.0 then
            T := (1.0 - Two_S) / Math.Sqrt (Two_S * (1.0 - S));
         elsif Two_S <= Half then
            declare
               X : constant R.Result :=
                 Conv (Bi.Beta_Inc_Inv (Df / 2.0, Half, Two_S));
            begin
               if not X.Ok then
                  return X;
               end if;
               T := Math.Sqrt (Df * ((1.0 - X.Value) / X.Value));
            end;
         else
            declare
               Z : constant R.Result :=
                 Conv (Bi.Beta_Inc_Inv (Half, Df / 2.0, 1.0 - Two_S));
            begin
               if not Z.Ok then
                  return Z;
               end if;
               T := Math.Sqrt (Df * (Z.Value / (1.0 - Z.Value)));
            end;
         end if;
         if not Finite (T) then
            return
              R.Fail
                (No_Value_Error
                   ("the result is not a finite value of the type"));
         end if;
         return R.Success (if Upper then T else -T);
      end;
   end Student_T_Ppf;

   function Student_T_Two_Sided_Quantile
     (Confidence, Df : Real) return R.Result
   is
      C1 : constant R.Result := Positive ("df", Df);
      C2 : constant R.Result := In_Range ("confidence", Confidence, 0.0, 1.0);
   begin
      if not C1.Ok then
         return C1;
      elsif not C2.Ok then
         return C2;
      end if;
      return Student_T_Ppf ((1.0 + Confidence) / 2.0, Df);
   end Student_T_Two_Sided_Quantile;

   function F_From_Y (Y, Yc, D1, D2 : Real) return R.Result;
   --  d2 y / (d1 yc), or No_Value on overflow.

   function F_From_Y (Y, Yc, D1, D2 : Real) return R.Result is
      V : constant Real := D2 * Y / (D1 * Yc);
   begin
      if Finite (V) then
         return R.Success (V);
      end if;
      return
        R.Fail
          (No_Value_Error ("the result is not a finite value of the type"));
   end F_From_Y;

   function F_Checks (Name : String; P, D1, D2 : Real) return R.Result;
   --  Invalid_Input "d1", "d2", then the probability.

   function F_Checks (Name : String; P, D1, D2 : Real) return R.Result is
      C1 : constant R.Result := Positive ("d1", D1);
      C2 : constant R.Result := Positive ("d2", D2);
   begin
      if not C1.Ok then
         return C1;
      elsif not C2.Ok then
         return C2;
      end if;
      return In_Range (Name, P, 0.0, 1.0);
   end F_Checks;

   function F_Quantile (P, D1, D2 : Real) return R.Result is
      C : constant R.Result := F_Checks ("p", P, D1, D2);
      A : constant Real := D1 / 2.0;
      B : constant Real := D2 / 2.0;
   begin
      if not C.Ok then
         return C;
      elsif P = 0.0 then
         return R.Success (0.0);
      elsif P <= Half then
         declare
            Y : constant R.Result := Conv (Bi.Beta_Inc_Inv (A, B, P));
         begin
            return
              (if Y.Ok then F_From_Y (Y.Value, 1.0 - Y.Value, D1, D2) else Y);
         end;
      end if;
      declare
         Yc : constant R.Result := Conv (Bi.Beta_Inc_Inv (B, A, 1.0 - P));
      begin
         return
           (if Yc.Ok then F_From_Y (1.0 - Yc.Value, Yc.Value, D1, D2) else Yc);
      end;
   end F_Quantile;

   function F_Quantile_Upper (Q, D1, D2 : Real) return R.Result is
      C : constant R.Result := F_Checks ("q", Q, D1, D2);
      A : constant Real := D1 / 2.0;
      B : constant Real := D2 / 2.0;
   begin
      if not C.Ok then
         return C;
      elsif Q = 1.0 then
         return R.Success (0.0);
      elsif Q <= Half then
         declare
            Yc : constant R.Result := Conv (Bi.Beta_Inc_Inv (B, A, Q));
         begin
            return
              (if Yc.Ok
               then F_From_Y (1.0 - Yc.Value, Yc.Value, D1, D2)
               else Yc);
         end;
      end if;
      declare
         Y : constant R.Result := Conv (Bi.Beta_Inc_Inv (A, B, 1.0 - Q));
      begin
         return
           (if Y.Ok then F_From_Y (Y.Value, 1.0 - Y.Value, D1, D2) else Y);
      end;
   end F_Quantile_Upper;

   function Binomial_Sf (K, N, P : Real) return R.Result is
      C1 : constant R.Result :=
        (if Finite (K) then R.Success (0.0) else Bad ("k", "must be finite"));
      C2 : constant R.Result :=
        (if Finite (K) and then Real'Floor (K) /= K
         then Bad ("k", "must be finite and inside the domain of the function")
         else R.Success (0.0));
      C3 : constant R.Result := Whole ("n", N);
      C4 : constant R.Result := In_Range ("p", P, 0.0, 1.0);
   begin
      if not C1.Ok then
         return C1;
      elsif not C2.Ok then
         return C2;
      elsif not C3.Ok then
         return C3;
      elsif not C4.Ok then
         return C4;
      elsif K < 0.0 then
         return R.Success (1.0);
      elsif K >= N then
         return R.Success (0.0);
      end if;
      return Conv (Ib.Beta_Inc (K + 1.0, N - K, P));
   end Binomial_Sf;

   function Neg_Binomial_Cdf (K, R_Count, P : Real) return R.Result is
      C1 : constant R.Result := Whole ("k", K);
      C2 : constant R.Result := Positive ("r", R_Count);
      C3 : constant R.Result := In_Range ("p", P, 0.0, 1.0);
   begin
      if not C1.Ok then
         return C1;
      elsif not C2.Ok then
         return C2;
      elsif not C3.Ok then
         return C3;
      end if;
      return Conv (Ib.Beta_Inc (R_Count, K + 1.0, P));
   end Neg_Binomial_Cdf;

end Ricemath_Special.Distributions;
