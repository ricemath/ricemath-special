with Ada.Numerics.Long_Elementary_Functions;
with Ricemath_Special.Bessel;
with Ricemath_Special.Gamma;

package body Ricemath_Special.Bessel_Real
  with SPARK_Mode => Off
is
   --  Float arithmetic is done in Long_Float, as the Rust module does.
   use Ada.Numerics.Long_Elementary_Functions;

   package Whole is new Ricemath_Special.Bessel (Long_Float);
   package G is new Ricemath_Special.Gamma (Long_Float);

   Pi         : constant Long_Float := Ada.Numerics.Pi;
   Max_Nu     : constant Long_Float := 200.0;
   Max_X      : constant Long_Float := 1.0e5;
   Max_CF     : constant := 400_000;
   Tiny       : constant Long_Float := 1.0e-300;
   Series_Err : constant Long_Float := 2.0 * 2.0**(-52);

   type Dd is record
      Hi, Lo : Long_Float;
   end record;

   function Two_Sum (A, B : Long_Float) return Dd;

   function Two_Sum (A, B : Long_Float) return Dd is
      S  : constant Long_Float := A + B;
      BB : constant Long_Float := S - A;
   begin
      return (S, (A - (S - BB)) + (B - BB));
   end Two_Sum;

   function Hi_Part (X : Long_Float) return Long_Float
   is (134_217_729.0 * X - (134_217_729.0 * X - X));

   function Two_Prod (A, B : Long_Float) return Dd;

   function Two_Prod (A, B : Long_Float) return Dd is
      P  : constant Long_Float := A * B;
      Ah : constant Long_Float := Hi_Part (A);
      Bh : constant Long_Float := Hi_Part (B);
   begin
      return
        (P,
         ((Ah * Bh - P) + Ah * (B - Bh) + (A - Ah) * Bh)
         + (A - Ah) * (B - Bh));
   end Two_Prod;
   --  The exact product error replaces the fused multiply-add of the Rust
   --  code, which Ada does not have.

   function Dd_Mul (A, B : Dd) return Dd;

   function Dd_Mul (A, B : Dd) return Dd is
      P : constant Dd := Two_Prod (A.Hi, B.Hi);
      E : constant Long_Float := P.Lo + (A.Hi * B.Lo + A.Lo * B.Hi);
      S : constant Long_Float := P.Hi + E;
   begin
      return (S, E - (S - P.Hi));
   end Dd_Mul;

   function Dd_Inv (A : Dd) return Dd;

   function Dd_Inv (A : Dd) return Dd is
      Q : constant Long_Float := 1.0 / A.Hi;
      P : constant Dd := Two_Prod (Q, A.Hi);
      R : constant Long_Float := ((1.0 - P.Hi) - P.Lo) - Q * A.Lo;
   begin
      return (Q, R * Q);
   end Dd_Inv;

   --  An internal result: two values or an error.
   type Pair (Ok : Boolean := False) is record
      case Ok is
         when True =>
            A, B : Long_Float := 0.0;

         when False =>
            Err : Error;
      end case;
   end record;

   function Fail (E : Error) return Pair
   is ((Ok => False, Err => E));
   function Done (A, B : Long_Float) return Pair
   is ((Ok => True, A => A, B => B));

   function Finite (V : Long_Float) return Boolean
   is (V = V and then abs V <= Long_Float'Last);

   function Whole_Order (V : Long_Float) return Boolean
   is (abs (Long_Float'Floor (V) - V) < 2.0**(-1022));

   Not_Supported : constant String :=
     "not supported: negative non-whole order at x = 0";
   Overflow_Text : constant String :=
     "the result is not a finite value of the type";
   JY_Text       : constant String :=
     "not supported: the series loses digits here "
     & "(x large, or nu near a whole number)";

   function Check (Nu, X : Long_Float) return Pair;

   function Check (Nu, X : Long_Float) return Pair is
   begin
      if not Finite (Nu) or else abs Nu > Max_Nu then
         return
           Fail
             (Invalid_Input_Error ("nu", "must be finite with |nu| <= 200"));
      elsif not Finite (X) or else X < 0.0 or else X > Max_X then
         return
           Fail
             (Invalid_Input_Error
                ("x", "must be finite with 0 <= x <= 100000"));
      end if;
      return Done (0.0, 0.0);
   end Check;

   function Infinity return Long_Float;

   function Infinity return Long_Float is
      Big : Long_Float := Long_Float'Last;
   begin
      Big := Big * 2.0;
      return Big;
   end Infinity;

   --  e^x K_v(x) for v >= 0, x > 0 by the trapezoid rule.
   function K_Base (V, X : Long_Float) return Long_Float;

   function K_Base (V, X : Long_Float) return Long_Float is
      H   : constant Long_Float := Long_Float'Min (0.45 / Sqrt (X), 0.2);
      Sum : Long_Float := 0.5;
      K   : Long_Float := 1.0;
   begin
      loop
         declare
            T    : constant Long_Float := K * H;
            S    : constant Long_Float := Sinh (0.5 * T);
            E    : constant Long_Float := 2.0 * X * S * S;
            Term : constant Long_Float := Exp (-E) * Cosh (V * T);
         begin
            Sum := Sum + Term;
            exit when
              (E > V * T + 3.0 and then Term < 1.0e-20 * Sum)
              or else K > 1.0e6;
         end;
         K := K + 1.0;
      end loop;
      return H * Sum;
   end K_Base;

   procedure K_Pair (Nu, X : Long_Float; Ks, Ks1 : out Long_Float);

   procedure K_Pair (Nu, X : Long_Float; Ks, Ks1 : out Long_Float) is
      N  : constant Long_Float := Long_Float'Rounding (Nu);
      Mu : constant Long_Float := Nu - N;
      A  : Long_Float := K_Base (abs Mu, X);
      B  : Long_Float := K_Base (Mu + 1.0, X);
      J  : Long_Float := 1.0;
   begin
      while J <= N loop
         declare
            W  : constant Long_Float := 2.0 * (Mu + J);
            P  : constant Long_Float := W * B;
            PE : constant Long_Float := Two_Prod (W, B).Lo;
            Q  : constant Long_Float := P / X;
            QX : constant Dd := Two_Prod (Q, X);
            C  : constant Long_Float :=
              A + (Q + (((P - QX.Hi) - QX.Lo) + PE) / X);
         begin
            A := B;
            B := C;
         end;
         J := J + 1.0;
      end loop;
      Ks := A;
      Ks1 := B;
   end K_Pair;

   function I_Ratio (V, X : Long_Float) return Pair;

   function I_Ratio (V, X : Long_Float) return Pair is
      F : Long_Float := Tiny;
      C : Long_Float := Tiny;
      D : Long_Float := 0.0;
   begin
      for J in 1 .. Max_CF loop
         declare
            B     : constant Long_Float := 2.0 * (V + Long_Float (J)) / X;
            Ratio : Long_Float;
         begin
            D := D + B;
            if D = 0.0 then
               D := Tiny;
            end if;
            C := B + 1.0 / C;
            if C = 0.0 then
               C := Tiny;
            end if;
            D := 1.0 / D;
            Ratio := C * D;
            F := F * Ratio;
            if abs (Ratio - 1.0) < 1.0e-16 then
               return Done (F, 0.0);
            end if;
         end;
      end loop;
      return
        Fail
          (No_Convergence_Error
             ("the continued fraction of the Bessel ratio"));
   end I_Ratio;

   function I_Series (Nu, X : Long_Float) return Long_Float;

   function I_Series (Nu, X : Long_Float) return Long_Float is
      Half : constant Long_Float := 0.5 * X;
      T    : Long_Float;
      Q    : constant Long_Float := Half * Half;
      Sum  : Long_Float;
      K    : Long_Float := 1.0;
   begin
      if Nu >= 0.0 then
         declare
            N  : constant Long_Float := Long_Float'Floor (Nu);
            Mu : constant Long_Float := Nu - N;
            J  : Long_Float := 1.0;
         begin
            T := Half**Mu / G.Gamma_Core (1.0 + Mu);
            while J <= N loop
               T := T * (Half / (Mu + J));
               J := J + 1.0;
            end loop;
         end;
      else
         T := Half**Nu / G.Gamma_Core (1.0 + Nu);
      end if;
      if not Finite (T) or else T = 0.0 then
         return T;
      end if;
      Sum := T;
      loop
         T := T * (Q / (K * (Nu + K)));
         Sum := Sum + T;
         exit when
           (K > -Nu and then abs T < 1.0e-18 * abs Sum) or else K > 200.0;
         K := K + 1.0;
      end loop;
      return Sum;
   end I_Series;

   --  e^-x I_nu(x) (A) and e^x K_|nu|(x) (B). Want_I False leaves A at 0.
   function IK_Scaled (Nu, X : Long_Float; Want_I : Boolean) return Pair;

   function IK_Scaled (Nu, X : Long_Float; Want_I : Boolean) return Pair is
      Abs_Nu : constant Long_Float := abs Nu;
   begin
      if Whole_Order (Nu) then
         declare
            N          : constant Natural := Natural (Abs_Nu);
            Ke         : Whole.Real_Array (0 .. N);
            Ie         : Whole.Real_Array (0 .. N);
            St         : Whole.R.Result;
            Is_V, Ks_V : Long_Float := 0.0;
         begin
            Whole.Bessel_Ke_Fill (X, Ke, St);
            Ks_V := (if St.Ok then Ke (N) else Infinity);
            if Want_I then
               Whole.Bessel_Ie_Fill (X, Ie, St);
               if not St.Ok then
                  return Fail (St.Failure);
               end if;
               Is_V := Ie (N);
            end if;
            return Done (Is_V, Ks_V);
         end;
      end if;
      declare
         Ks, Ks1 : Long_Float;
         Is_V    : Long_Float;
         Neg     : constant Boolean := Nu < 0.0;
      begin
         K_Pair (Abs_Nu, X, Ks, Ks1);
         if not Want_I then
            return Done (0.0, Ks);
         end if;
         if X <= 2.0 then
            Is_V := I_Series ((if Neg then Nu else Abs_Nu), X) * Exp (-X);
         else
            declare
               Rt : constant Pair := I_Ratio (Abs_Nu, X);
            begin
               if not Rt.Ok then
                  return Rt;
               end if;
               Is_V := 1.0 / (X * (Ks1 + Rt.A * Ks));
               if Neg then
                  Is_V :=
                    Is_V
                    + (2.0 / Pi) * G.Sin_Pi (Abs_Nu) * Exp (-2.0 * X) * Ks;
               end if;
            end;
         end if;
         return Done (Is_V, Ks);
      end;
   end IK_Scaled;

   function Up (V, X : Long_Float) return Long_Float;

   function Up (V, X : Long_Float) return Long_Float is
      H : constant Long_Float := Exp (0.5 * X);
   begin
      return V * H * H;
   end Up;

   function Down (V, X : Long_Float) return Long_Float;

   function Down (V, X : Long_Float) return Long_Float is
      H : constant Long_Float := Exp (-0.5 * X);
   begin
      return V * H * H;
   end Down;

   function I_At_Zero (Nu : Long_Float) return Pair;

   function I_At_Zero (Nu : Long_Float) return Pair is
   begin
      if Nu = 0.0 then
         return Done (1.0, 0.0);
      elsif Nu > 0.0 or else Whole_Order (Nu) then
         return Done (0.0, 0.0);
      end if;
      return Fail (No_Value_Error (Not_Supported));
   end I_At_Zero;

   --  Series of J_o(x) (A) and the largest term (B), o not a negative
   --  whole number, x > 0.
   function Gamma_1p (A : Long_Float) return Long_Float;

   function Gamma_1p (A : Long_Float) return Long_Float is
      R : Dd := (1.0, 0.0);
      J : Long_Float := 1.0;
   begin
      if A <= 0.25 then
         return Exp (G.Ln_Gamma_1p (A));
      end if;
      while J < 20.0 loop
         R := Dd_Mul (R, Dd_Mul ((J, 0.0), Dd_Inv (Two_Sum (A, J))));
         J := J + 1.0;
      end loop;
      return (R.Hi + R.Lo) * Exp (G.Ln_Gamma_Difference (20.0, A));
   end Gamma_1p;

   function J_Series (O, X : Long_Float) return Pair;

   function J_Series (O, X : Long_Float) return Pair is
      H  : constant Long_Float := 0.5 * X;
      IH : constant Dd := Dd_Inv ((H, 0.0));
      T  : Dd;
      Tv : Long_Float;
   begin
      if O >= 0.0 then
         declare
            N  : constant Long_Float := Long_Float'Floor (O);
            Mu : constant Long_Float := O - N;
            J  : Long_Float := 1.0;
         begin
            T := (H**Mu / Gamma_1p (Mu), 0.0);
            while J <= N loop
               T := Dd_Mul (T, Dd_Mul ((H, 0.0), Dd_Inv (Two_Sum (Mu, J))));
               J := J + 1.0;
            end loop;
         end;
      else
         declare
            A  : constant Long_Float := -O;
            N  : constant Long_Float := Long_Float'Floor (A);
            F  : constant Long_Float := A - N;
            Gv : Long_Float := H**(-F) * Gamma_1p (F) * (-G.Sin_Pi (O) / Pi);
            J  : Long_Float := 1.0;
         begin
            if N < 1.0 then
               Gv := Gv / F;
            end if;
            T := (Gv, 0.0);
            while J < N loop
               T := Dd_Mul (T, Dd_Mul (Two_Sum (F, J), IH));
               J := J + 1.0;
            end loop;
            if N >= 1.0 then
               T := Dd_Mul (T, IH);
            end if;
         end;
      end if;
      Tv := T.Hi + T.Lo;
      if not Finite (Tv) or else Tv = 0.0 then
         return Done (Tv, abs Tv);
      end if;
      declare
         Q   : constant Long_Float := -H * H;
         Sum : Long_Float := Tv;
         Big : Long_Float := abs Tv;
         K   : Long_Float := 1.0;
      begin
         loop
            Tv := Tv * (Q / (K * (O + K)));
            Sum := Sum + Tv;
            Big := Long_Float'Max (Big, abs Tv);
            exit when
              (K > -O and then abs Tv < 1.0e-18 * Big) or else K > 500.0;
            K := K + 1.0;
         end loop;
         return Done (Sum, Big);
      end;
   end J_Series;

   --  J (A) and Y (B) for x > 0. Y stays 0 when Want_Y is False.
   function JY_Core (Nu, X : Long_Float; Want_Y : Boolean) return Pair;

   function JY_Core (Nu, X : Long_Float; Want_Y : Boolean) return Pair is
   begin
      if Whole_Order (Nu) then
         declare
            N    : constant Natural := Natural (abs Nu);
            Sign : constant Long_Float :=
              (if Nu < 0.0 and then N mod 2 = 1 then -1.0 else 1.0);
            Jv   : Whole.Real_Array (0 .. N);
            Yv   : Whole.Real_Array (0 .. N);
            St   : Whole.R.Result;
         begin
            Whole.Bessel_J_Fill (X, Jv, St);
            if not St.Ok then
               return Fail (St.Failure);
            end if;
            if not Want_Y then
               return Done (Sign * Jv (N), 0.0);
            end if;
            Whole.Bessel_Y_Fill (X, Yv, St);
            if not St.Ok then
               return Fail (St.Failure);
            end if;
            return Done (Sign * Jv (N), Sign * Yv (N));
         end;
      end if;
      declare
         Js   : constant Pair := J_Series (Nu, X);
         J    : constant Long_Float := Js.A;
         Jerr : constant Long_Float := Series_Err * Js.B;
      begin
         if not (Finite (J)
                 and then (Jerr <= 2.0e-15 * abs J or else Jerr <= 2.0e-15))
         then
            return Fail (No_Value_Error (JY_Text));
         end if;
         if not Want_Y then
            return Done (J, 0.0);
         end if;
         declare
            Jn   : constant Pair := J_Series (-Nu, X);
            S    : constant Long_Float := G.Sin_Pi (Nu);
            C    : constant Long_Float := G.Cos_Pi (Nu);
            Y    : constant Long_Float := (J * C - Jn.A) / S;
            Yerr : Long_Float;
         begin
            if not Finite (Y) then
               return Fail (No_Value_Error (Overflow_Text));
            end if;
            Yerr := Series_Err * (Js.B * abs C + Jn.B) / abs S;
            if not (Yerr <= 2.0e-15 * abs Y or else Yerr <= 2.0e-15) then
               return Fail (No_Value_Error (JY_Text));
            end if;
            return Done (J, Y);
         end;
      end;
   end JY_Core;

   function Y_At_Zero (Nu : Long_Float) return Pair;

   function Y_At_Zero (Nu : Long_Float) return Pair is
   begin
      if Whole_Order (Nu) then
         if Nu < 0.0 and then abs (Long_Float'Remainder (abs Nu, 2.0)) > 0.5
         then
            return Done (Infinity, 0.0);
         end if;
         return Done (-Infinity, 0.0);
      elsif Nu > 0.0 then
         return Done (-Infinity, 0.0);
      end if;
      return Fail (No_Value_Error (Not_Supported));
   end Y_At_Zero;

   function Big (V : Real) return Real
   is (V);
   pragma No_Inline (Big);
   --  Not static, so that Infinity is not folded at compile time.

   --  Conversion to the type. Infinity is kept (the limit at x = 0).
   function Fits (V : Long_Float) return Boolean
   is (Finite (V) and then abs V <= Long_Float (Real'Last));

   function Out_Value (V : Long_Float) return R.Result
   is (if V = V and then V > Long_Float'Last
       then R.Success (Big (Real'Last) * 2.0)
       elsif V = V and then V < -Long_Float'Last
       then R.Success (-(Big (Real'Last) * 2.0))
       else R.Success (Real (V)));

   function Real_Value (V : Long_Float) return R.Result
   is (if Fits (V)
       then Out_Value (V)
       else R.Fail (No_Value_Error (Overflow_Text)));

   function Pick (P : Pair; Pick_A : Boolean) return R.Result
   is (if not P.Ok
       then R.Fail (P.Err)
       elsif Finite (if Pick_A then P.A else P.B)
       then Real_Value (if Pick_A then P.A else P.B)
       else Out_Value (if Pick_A then P.A else P.B));

   function I_Common (Nu, X : Real; Scaled : Boolean) return R.Result;

   function I_Common (Nu, X : Real; Scaled : Boolean) return R.Result is
      N  : constant Long_Float := Long_Float (Nu);
      Xf : constant Long_Float := Long_Float (X);
      C  : constant Pair := Check (N, Xf);
   begin
      if not C.Ok then
         return R.Fail (C.Err);
      elsif Xf = 0.0 then
         return Pick (I_At_Zero (N), True);
      end if;
      declare
         P : constant Pair := IK_Scaled (N, Xf, True);
      begin
         if not P.Ok then
            return R.Fail (P.Err);
         end if;
         return Real_Value (if Scaled then P.A else Up (P.A, Xf));
      end;
   end I_Common;

   function K_Common (Nu, X : Real; Scaled : Boolean) return R.Result;

   function K_Common (Nu, X : Real; Scaled : Boolean) return R.Result is
      N  : constant Long_Float := Long_Float (Nu);
      Xf : constant Long_Float := Long_Float (X);
      C  : constant Pair := Check (N, Xf);
   begin
      if not C.Ok then
         return R.Fail (C.Err);
      elsif Xf = 0.0 then
         return Out_Value (Infinity);
      end if;
      declare
         P : constant Pair := IK_Scaled (N, Xf, False);
      begin
         if not P.Ok then
            return R.Fail (P.Err);
         end if;
         return Real_Value (if Scaled then P.B else Down (P.B, Xf));
      end;
   end K_Common;

   function Bessel_I_Nu (Nu, X : Real) return R.Result
   is (I_Common (Nu, X, False));
   function Bessel_I_Nu_Scaled (Nu, X : Real) return R.Result
   is (I_Common (Nu, X, True));
   function Bessel_K_Nu (Nu, X : Real) return R.Result
   is (K_Common (Nu, X, False));
   function Bessel_K_Nu_Scaled (Nu, X : Real) return R.Result
   is (K_Common (Nu, X, True));

   function Bessel_J_Nu (Nu, X : Real) return R.Result is
      N  : constant Long_Float := Long_Float (Nu);
      Xf : constant Long_Float := Long_Float (X);
      C  : constant Pair := Check (N, Xf);
   begin
      if not C.Ok then
         return R.Fail (C.Err);
      elsif Xf = 0.0 then
         return Pick (I_At_Zero (N), True);
      end if;
      return Pick (JY_Core (N, Xf, False), True);
   end Bessel_J_Nu;

   function Bessel_Y_Nu (Nu, X : Real) return R.Result is
      N  : constant Long_Float := Long_Float (Nu);
      Xf : constant Long_Float := Long_Float (X);
      C  : constant Pair := Check (N, Xf);
   begin
      if not C.Ok then
         return R.Fail (C.Err);
      elsif Xf = 0.0 then
         return Pick (Y_At_Zero (N), True);
      end if;
      return Pick (JY_Core (N, Xf, True), False);
   end Bessel_Y_Nu;

   procedure Bessel_JY_Nu
     (Nu, X : Real; Pair : out JY_Pair; Status : out R.Result)
   is
      N  : constant Long_Float := Long_Float (Nu);
      Xf : constant Long_Float := Long_Float (X);
      C  : constant Bessel_Real.Pair := Check (N, Xf);
      P  : Bessel_Real.Pair;
   begin
      Pair := (others => 0.0);
      Status := R.Success (0.0);
      if not C.Ok then
         Status := R.Fail (C.Err);
         return;
      elsif Xf = 0.0 then
         declare
            Jz : constant Bessel_Real.Pair := I_At_Zero (N);
            Yz : constant Bessel_Real.Pair := Y_At_Zero (N);
         begin
            if not Jz.Ok then
               Status := R.Fail (Jz.Err);
               return;
            elsif not Yz.Ok then
               Status := R.Fail (Yz.Err);
               return;
            end if;
            P := Done (Jz.A, Yz.A);
         end;
      else
         P := JY_Core (N, Xf, True);
      end if;
      if not P.Ok then
         Status := R.Fail (P.Err);
      elsif not (Fits (P.A) and then (Fits (P.B) or else not Finite (P.B)))
      then
         Status := R.Fail (No_Value_Error (Overflow_Text));
      else
         Pair.J := Real (P.A);
         Pair.Y := Out_Value (P.B).Value;
      end if;
   end Bessel_JY_Nu;

   procedure Bessel_IK_Nu
     (Nu, X : Real; Pair : out IK_Pair; Status : out R.Result)
   is
      N  : constant Long_Float := Long_Float (Nu);
      Xf : constant Long_Float := Long_Float (X);
      C  : constant Bessel_Real.Pair := Check (N, Xf);
   begin
      Pair := (others => 0.0);
      Status := R.Success (0.0);
      if not C.Ok then
         Status := R.Fail (C.Err);
         return;
      elsif Xf = 0.0 then
         declare
            Iz : constant Bessel_Real.Pair := I_At_Zero (N);
         begin
            if not Iz.Ok then
               Status := R.Fail (Iz.Err);
               return;
            end if;
            Pair.I := Real (Iz.A);
            Pair.K := Out_Value (Infinity).Value;
            return;
         end;
      end if;
      declare
         P : constant Bessel_Real.Pair := IK_Scaled (N, Xf, True);
      begin
         if not P.Ok then
            Status := R.Fail (P.Err);
            return;
         end if;
         declare
            Iv : constant Long_Float := Up (P.A, Xf);
            Kv : constant Long_Float := Down (P.B, Xf);
         begin
            if not (Fits (Iv) and then Fits (Kv)) then
               Status := R.Fail (No_Value_Error (Overflow_Text));
            else
               Pair := (I => Real (Iv), K => Real (Kv));
            end if;
         end;
      end;
   end Bessel_IK_Nu;

end Ricemath_Special.Bessel_Real;
