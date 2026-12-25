with Ada.Numerics.Long_Elementary_Functions;
with Ricemath_Special.Gamma;
with Ricemath_Special.Polygamma;
with Ricemath_Special.Zeta_Complex_Consts;

package body Ricemath_Special.Zeta_Complex
  with SPARK_Mode => Off
is
   --  A port of the Rust module zeta_complex: the same Euler-Maclaurin sum,
   --  reflection formula, theta series, Riemann-Siegel sum, Gram-block scan
   --  and Conrey characters. The work is done in Long_Float and the result is
   --  rounded to Real.
   use Ada.Numerics.Long_Elementary_Functions;
   use Ricemath_Special.Zeta_Complex_Consts;

   package G64 is new Ricemath_Special.Gamma (Long_Float);
   package P64 is new Ricemath_Special.Polygamma (G64);

   Pi  : constant Long_Float := Ada.Numerics.Pi;
   Ln2 : constant Long_Float := 0.693_147_180_559_945_309_417_232_121_458;

   Max_Im_S   : constant Long_Float := 1.0e4;
   Max_Re_S   : constant Long_Float := 200.0;
   Max_T      : constant Long_Float := 1.0e6;
   Max_Im_L   : constant Long_Float := 1.0e3;
   Max_Re_L   : constant Long_Float := 100.0;
   Rs_From    : constant Long_Float := 1.0e4;
   Theta_From : constant Long_Float := 50.0;
   Max_Zero   : constant := 10_000;
   Max_Gram   : constant := 10_001;
   Tiny       : constant Long_Float := 2.0**(-1022);

   type Cx is record
      Rl, Ig : Long_Float;
   end record;
   --  A complex number in Long_Float.

   Zero : constant Cx := (0.0, 0.0);

   function Is_Value (A, B : Long_Float) return Boolean
   is (abs (A - B) < Tiny);

   function Finite (X : Real) return Boolean
   is (abs X <= Real'Last);

   function Bad (Name, Reason : String) return Error
   is (Invalid_Input_Error (Name, Reason));

   function Cmul (A, B : Cx) return Cx
   is (A.Rl * B.Rl - A.Ig * B.Ig, A.Rl * B.Ig + A.Ig * B.Rl);

   function Cdiv (A, B : Cx) return Cx;

   function Cdiv (A, B : Cx) return Cx is
      D : constant Long_Float := B.Rl * B.Rl + B.Ig * B.Ig;
   begin
      return
        ((A.Rl * B.Rl + A.Ig * B.Ig) / D, (A.Ig * B.Rl - A.Rl * B.Ig) / D);
   end Cdiv;

   function Cexp (A : Cx) return Cx;

   function Cexp (A : Cx) return Cx is
      M : constant Long_Float := Exp (A.Rl);
   begin
      return (M * Cos (A.Ig), M * Sin (A.Ig));
   end Cexp;

   function Clog (A : Cx) return Cx
   is (0.5 * Log (A.Rl * A.Rl + A.Ig * A.Ig), Arctan (A.Ig, A.Rl));

   function To_Complex (C : Cx) return Complex_Result;

   function To_Complex (C : Cx) return Complex_Result is
      Limit : constant Long_Float := Long_Float (Real'Last);
   begin
      if not (abs C.Rl <= Limit and then abs C.Ig <= Limit) then
         return
           (Ok      => False,
            Failure =>
              No_Value_Error ("the result is not a finite value of the type"));
      end if;
      return (Ok => True, Re => Real (C.Rl), Im => Real (C.Ig));
   end To_Complex;

   function To_Result (V : Long_Float) return R.Result;

   function To_Result (V : Long_Float) return R.Result is
   begin
      if not (abs V <= Long_Float (Real'Last)) then
         return
           R.Fail
             (No_Value_Error ("the result is not a finite value of the type"));
      end if;
      return R.Success (Real (V));
   end To_Result;

   function Fail_Complex (E : Error) return Complex_Result
   is (Ok => False, Failure => E);

   --  Euler-Maclaurin sum of the Hurwitz zeta function, Re s >= 0, a > 0.
   function Hurwitz_Em (S : Cx; A : Long_Float) return Cx;

   function Hurwitz_Em (S : Cx; A : Long_Float) return Cx is
      Mag : constant Long_Float := Sqrt (S.Rl * S.Rl + S.Ig * S.Ig);
      N   : constant Long_Float :=
        Long_Float'Max (10.0, Long_Float'Ceiling (0.8 * Mag));
      Sum : Cx := Zero;
      K   : Long_Float := 0.0;
   begin
      while K < N loop
         declare
            L  : constant Long_Float := Log (K + A);
            M  : constant Long_Float := Exp (-S.Rl * L);
            Ph : constant Long_Float := -S.Ig * L;
         begin
            Sum.Rl := Sum.Rl + M * Cos (Ph);
            Sum.Ig := Sum.Ig + M * Sin (Ph);
         end;
         K := K + 1.0;
      end loop;
      declare
         X    : constant Long_Float := N + A;
         Lx   : constant Long_Float := Log (X);
         M    : constant Long_Float := Exp (-S.Rl * Lx);
         Xs   : constant Cx := (M * Cos (S.Ig * Lx), -M * Sin (S.Ig * Lx));
         T1   : constant Cx :=
           Cdiv ((Xs.Rl * X, Xs.Ig * X), (S.Rl - 1.0, S.Ig));
         W    : Cx := (Xs.Rl / X, Xs.Ig / X);
         Inv2 : constant Long_Float := 1.0 / (X * X);
         P    : Cx := S;
         Kk   : Long_Float := 0.0;
      begin
         Sum.Rl := Sum.Rl + T1.Rl + 0.5 * Xs.Rl;
         Sum.Ig := Sum.Ig + T1.Ig + 0.5 * Xs.Ig;
         for C of Em_C loop
            Kk := Kk + 1.0;
            declare
               T  : constant Cx := Cmul (P, W);
               F1 : constant Cx := (S.Rl + 2.0 * Kk - 1.0, S.Ig);
               F2 : constant Cx := (S.Rl + 2.0 * Kk, S.Ig);
            begin
               Sum.Rl := Sum.Rl + C * T.Rl;
               Sum.Ig := Sum.Ig + C * T.Ig;
               P := Cmul (P, Cmul (F1, F2));
               W := (W.Rl * Inv2, W.Ig * Inv2);
            end;
         end loop;
      end;
      return Sum;
   end Hurwitz_Em;

   --  ln Gamma (z) for Re z > 0, the imaginary part continuous in Im z.
   function Ln_Gamma (Zr, Zi : Long_Float) return Cx;

   function Ln_Gamma (Zr, Zi : Long_Float) return Cx is
      Sr : Long_Float := 0.0;
      Si : Long_Float := 0.0;
      X  : Long_Float := Zr;
   begin
      while X < 20.0 loop
         Sr := Sr + 0.5 * Log (X * X + Zi * Zi);
         Si := Si + Arctan (Zi, X);
         X := X + 1.0;
      end loop;
      declare
         Z    : constant Cx := (X, Zi);
         Lz   : constant Cx := Clog (Z);
         Rr   : Cx := Cmul ((Z.Rl - 0.5, Z.Ig), Lz);
         Inv  : constant Cx := Cdiv ((1.0, 0.0), Z);
         Inv2 : constant Cx := Cmul (Inv, Inv);
         Pw   : Cx := Inv;
      begin
         Rr.Rl := Rr.Rl - Z.Rl + 0.5 * Log (2.0 * Pi);
         Rr.Ig := Rr.Ig - Z.Ig;
         for C of Stirling loop
            Rr.Rl := Rr.Rl + C * Pw.Rl;
            Rr.Ig := Rr.Ig + C * Pw.Ig;
            Pw := Cmul (Pw, Inv2);
         end loop;
         return (Rr.Rl - Sr, Rr.Ig - Si);
      end;
   end Ln_Gamma;

   --  ln sin (w) modulo 2 pi i.
   function Ln_Sin (W : Cx) return Cx;

   function Ln_Sin (W : Cx) return Cx is
      V    : constant Cx := (if W.Ig < 0.0 then (-W.Rl, -W.Ig) else W);
      E    : constant Cx := Cexp ((-2.0 * V.Ig, 2.0 * V.Rl));
      L    : constant Cx := Clog ((1.0 - E.Rl, -E.Ig));
      Base : constant Cx := (V.Ig - Ln2 + L.Rl, -V.Rl + 0.5 * Pi + L.Ig);
   begin
      return (if W.Ig < 0.0 then (Base.Rl, Base.Ig + Pi) else Base);
   end Ln_Sin;

   function Zeta_F64 (S : Cx) return Cx;

   function Zeta_F64 (S : Cx) return Cx is
   begin
      if S.Rl >= 0.0 then
         return Hurwitz_Em (S, 1.0);
      end if;
      declare
         One_S : constant Cx := (1.0 - S.Rl, -S.Ig);
         G     : constant Cx := Ln_Gamma (One_S.Rl, One_S.Ig);
         Sn    : constant Cx := Ln_Sin ((0.5 * Pi * S.Rl, 0.5 * Pi * S.Ig));
         Ln_Pi : constant Long_Float := Log (Pi);
         L     : constant Cx :=
           (S.Rl * Ln2 + (S.Rl - 1.0) * Ln_Pi + Sn.Rl + G.Rl,
            S.Ig * Ln2 + S.Ig * Ln_Pi + Sn.Ig + G.Ig);
      begin
         return Cmul (Cexp (L), Hurwitz_Em (One_S, 1.0));
      end;
   end Zeta_F64;

   function Check_S (Re, Im : Long_Float) return Error;

   function Check_S (Re, Im : Long_Float) return Error is
   begin
      if abs Re > Max_Re_S then
         return Bad ("re", "must satisfy |re| <= 200 (the measured range)");
      elsif abs Im > Max_Im_S then
         return Bad ("im", "must satisfy |im| <= 10000 (the measured range)");
      end if;
      return No_Value_Error ("ok");
   end Check_S;

   function S_Is_Pole (Re, Im : Long_Float) return Boolean
   is (Is_Value (Re, 1.0) and then Is_Value (Im, 0.0));

   function S_In_Range (Re, Im : Long_Float) return Boolean
   is (abs Re <= Max_Re_S and then abs Im <= Max_Im_S);

   function Range_Error (Re, Im : Long_Float) return Error
   is (Check_S (Re, Im));

   function Zeta_Complex (Re, Im : Real) return Complex_Result is
      Rr : constant Long_Float := Long_Float (Re);
      Ii : constant Long_Float := Long_Float (Im);
   begin
      if not Finite (Re) then
         return Fail_Complex (Bad ("re", "must be finite"));
      elsif not Finite (Im) then
         return Fail_Complex (Bad ("im", "must be finite"));
      elsif not S_In_Range (Rr, Ii) then
         return Fail_Complex (Range_Error (Rr, Ii));
      elsif S_Is_Pole (Rr, Ii) then
         return Fail_Complex (No_Value_Error ("zeta has a pole at s = 1"));
      end if;
      if Ii = 0.0
        and then Rr < 0.0
        and then Is_Value (Rr, Long_Float'Floor (Rr))
        and then Rr = 2.0 * Long_Float'Floor (Rr / 2.0)
      then
         return To_Complex (Zero);
      end if;
      return To_Complex (Zeta_F64 ((Rr, Ii)));
   end Zeta_Complex;

   function Hurwitz_Zeta_Complex (Re, Im, A : Real) return Complex_Result is
      Rr : constant Long_Float := Long_Float (Re);
      Ii : constant Long_Float := Long_Float (Im);
      Q  : constant Long_Float := Long_Float (A);
   begin
      if not Finite (Re) then
         return Fail_Complex (Bad ("re", "must be finite"));
      elsif not Finite (Im) then
         return Fail_Complex (Bad ("im", "must be finite"));
      elsif not Finite (A) then
         return Fail_Complex (Bad ("a", "must be finite"));
      elsif Q <= 0.0 or else Q > 1000.0 then
         return Fail_Complex (Bad ("a", "must satisfy 0 < a <= 1000"));
      elsif Rr < 0.0 then
         return Fail_Complex (Bad ("re", "must be at least 0"));
      elsif not S_In_Range (Rr, Ii) then
         return Fail_Complex (Range_Error (Rr, Ii));
      elsif S_Is_Pole (Rr, Ii) then
         return Fail_Complex (No_Value_Error ("zeta has a pole at s = 1"));
      end if;
      return To_Complex (Hurwitz_Em ((Rr, Ii), Q));
   end Hurwitz_Zeta_Complex;

   function Theta_F64 (T : Long_Float) return Long_Float;

   function Theta_F64 (T : Long_Float) return Long_Float is
      Tp : constant Long_Float := abs T;
      V  : Long_Float;
   begin
      if Tp >= Theta_From then
         declare
            T2 : constant Long_Float := Tp * Tp;
         begin
            V :=
              0.5
              * Tp
              * Log (Tp / (2.0 * Pi))
              - 0.5 * Tp
              - Pi / 8.0
              + 1.0 / (48.0 * Tp)
              + 7.0 / (5760.0 * T2 * Tp)
              + 31.0 / (80640.0 * T2 * T2 * Tp);
         end;
      else
         V := Ln_Gamma (0.25, 0.5 * Tp).Ig - 0.5 * Tp * Log (Pi);
      end if;
      return (if T < 0.0 then -V else V);
   end Theta_F64;

   function Check_T (T : Real) return Error;

   function Check_T (T : Real) return Error is
   begin
      if not Finite (T) then
         return Bad ("t", "must be finite");
      elsif abs Long_Float (T) > Max_T then
         return Bad ("t", "must satisfy |t| <= 1e6 (the measured range)");
      end if;
      return No_Value_Error ("ok");
   end Check_T;

   function T_Ok (T : Real) return Boolean
   is (Finite (T) and then abs Long_Float (T) <= Max_T);

   function Riemann_Siegel_Theta (T : Real) return R.Result is
   begin
      if not T_Ok (T) then
         return R.Fail (Check_T (T));
      end if;
      return To_Result (Theta_F64 (Long_Float (T)));
   end Riemann_Siegel_Theta;

   --  The d-th derivative of Psi at p from the Taylor series about 1/2.
   function Psi_Deriv (P : Long_Float; D : Natural) return Long_Float;

   function Psi_Deriv (P : Long_Float; D : Natural) return Long_Float is
      U   : constant Long_Float := P - 0.5;
      Acc : Long_Float := 0.0;
   begin
      for N in reverse D .. Psi'Last loop
         declare
            Ff : Long_Float := 1.0;
            M  : Long_Float := Long_Float (N);
         begin
            for J in 1 .. D loop
               Ff := Ff * M;
               M := M - 1.0;
            end loop;
            Acc := Acc * U + Psi (N) * Ff;
         end;
      end loop;
      return Acc;
   end Psi_Deriv;

   function Riemann_Siegel_Z (T : Long_Float) return Long_Float;

   function Riemann_Siegel_Z (T : Long_Float) return Long_Float is
      Big_T : constant Long_Float := T / (2.0 * Pi);
      A     : constant Long_Float := Sqrt (Big_T);
      N_Max : constant Long_Float := Long_Float'Floor (A);
      P     : constant Long_Float := A - N_Max;
      Th    : constant Long_Float := Theta_F64 (T);
      Sum   : Long_Float := 0.0;
      N     : Long_Float := 1.0;
      Pi2   : constant Long_Float := Pi * Pi;
      C0    : constant Long_Float := Psi_Deriv (P, 0);
      C1    : constant Long_Float := -Psi_Deriv (P, 3) / (96.0 * Pi2);
      C2    : constant Long_Float :=
        Psi_Deriv (P, 2)
        / (64.0 * Pi2)
        + Psi_Deriv (P, 6) / (18_432.0 * Pi2 * Pi2);
      Rem2  : constant Long_Float :=
        N_Max - 2.0 * Long_Float'Floor (N_Max / 2.0);
      Sign  : constant Long_Float := (if Rem2 > 0.5 then 1.0 else -1.0);
   begin
      while N <= N_Max loop
         Sum := Sum + Exp (-0.5 * Log (N)) * Cos (Th - T * Log (N));
         N := N + 1.0;
      end loop;
      return 2.0 * Sum + Sign * Big_T**(-0.25) * (C0 + C1 / A + C2 / Big_T);
   end Riemann_Siegel_Z;

   function Hardy_F64 (T : Long_Float) return Long_Float;

   function Hardy_F64 (T : Long_Float) return Long_Float is
      Tp : constant Long_Float := abs T;
   begin
      if Tp >= Rs_From then
         return Riemann_Siegel_Z (Tp);
      end if;
      declare
         Z  : constant Cx := Zeta_F64 ((0.5, Tp));
         Th : constant Long_Float := Theta_F64 (Tp);
      begin
         return Cos (Th) * Z.Rl - Sin (Th) * Z.Ig;
      end;
   end Hardy_F64;

   function Hardy_Z (T : Real) return R.Result is
   begin
      if not T_Ok (T) then
         return R.Fail (Check_T (T));
      end if;
      return To_Result (Hardy_F64 (Long_Float (T)));
   end Hardy_Z;

   function Gram_F64 (N : Integer) return Long_Float;

   function Gram_F64 (N : Integer) return Long_Float is
      Target : constant Long_Float := Long_Float (N) * Pi;
      Lo     : Long_Float := 7.0;
      Hi     : Long_Float := 20.0;
      T      : Long_Float;
   begin
      while Theta_F64 (Hi) < Target loop
         Hi := Hi * 1.5;
      end loop;
      T := Hi;
      for Iter in 1 .. 200 loop
         declare
            F    : constant Long_Float := Theta_F64 (T) - Target;
            H    : constant Long_Float := 1.0e-4 * T;
            D    : constant Long_Float :=
              (Theta_F64 (T + H) - Theta_F64 (T - H)) / (2.0 * H);
            Tn   : Long_Float;
            Done : Boolean;
         begin
            if F > 0.0 then
               Hi := T;
            else
               Lo := T;
            end if;
            Tn := T - F / D;
            if not (Tn > Lo and then Tn < Hi) then
               Tn := Lo + (Hi - Lo) / 2.0;
            end if;
            Done := abs (Tn - T) <= 4.0e-16 * T or else Hi - Lo <= 4.0e-16 * T;
            T := Tn;
            exit when Done;
         end;
      end loop;
      return T;
   end Gram_F64;

   function Gram_Point (N : Integer) return R.Result is
   begin
      if N < -1 or else N > Max_Gram then
         return R.Fail (Bad ("n", "must satisfy -1 <= n <= 10001"));
      end if;
      return To_Result (Gram_F64 (N));
   end Gram_Point;

   function Good_Gram (M : Integer; G : out Long_Float) return Boolean;

   function Good_Gram (M : Integer; G : out Long_Float) return Boolean is
   begin
      G := Gram_F64 (M);
      declare
         Z : constant Long_Float := Hardy_F64 (G);
      begin
         return (if M mod 2 = 0 then Z > 0.0 else Z < 0.0);
      end;
   end Good_Gram;

   --  Illinois refinement of a sign change of Z in [l, r].
   function Refine (L0, R0 : Long_Float) return Long_Float;

   function Refine (L0, R0 : Long_Float) return Long_Float is
      L    : Long_Float := L0;
      Rr   : Long_Float := R0;
      Fl   : Long_Float := Hardy_F64 (L);
      Fr   : Long_Float := Hardy_F64 (Rr);
      Side : Integer := 0;
   begin
      for Iter in 1 .. 100 loop
         declare
            M  : constant Long_Float := (L * Fr - Rr * Fl) / (Fr - Fl);
            Fm : constant Long_Float := Hardy_F64 (M);
         begin
            if Fm = 0.0 or else Rr - L <= 2.0e-15 * Rr then
               return M;
            end if;
            if Fm * Fr > 0.0 then
               Rr := M;
               Fr := Fm;
               if Side = -1 then
                  Fl := Fl * 0.5;
               end if;
               Side := -1;
            else
               L := M;
               Fl := Fm;
               if Side = 1 then
                  Fr := Fr * 0.5;
               end if;
               Side := 1;
            end if;
            if Rr - L <= 2.0e-15 * Rr then
               return L + (Rr - L) / 2.0;
            end if;
         end;
      end loop;
      return L + (Rr - L) / 2.0;
   end Refine;

   type Bracket (Found : Boolean := False) is record
      case Found is
         when True =>
            Lo, Hi : Long_Float;

         when False =>
            null;
      end case;
   end record;

   procedure Count_Changes
     (Lo, Hi : Long_Float;
      M, K   : Positive;
      Count  : out Natural;
      Pick   : out Bracket);

   --  Count the sign changes of Z on [Lo, Hi] in M steps; Count is the
   --  number found and Pick the bracket of the K-th one.
   procedure Count_Changes
     (Lo, Hi : Long_Float;
      M, K   : Positive;
      Count  : out Natural;
      Pick   : out Bracket)
   is
      H  : constant Long_Float := (Hi - Lo) / Long_Float (M);
      X0 : Long_Float := Lo;
      Z0 : Long_Float := Hardy_F64 (Lo);
   begin
      Count := 0;
      Pick := (Found => False);
      for I in 1 .. M loop
         declare
            X1 : constant Long_Float :=
              (if I = M then Hi else Lo + H * Long_Float (I));
            Z1 : constant Long_Float := Hardy_F64 (X1);
         begin
            if Z0 * Z1 < 0.0 then
               Count := Count + 1;
               if Count = K then
                  Pick := (Found => True, Lo => X0, Hi => X1);
               end if;
            end if;
            X0 := X1;
            Z0 := Z1;
         end;
      end loop;
   end Count_Changes;

   --  The K-th (from 1) sign change of Z in [Lo, Hi] when there are exactly
   --  Want of them.
   function Scan_Block
     (Lo, Hi : Long_Float; Want, K : Positive) return Bracket;

   function Scan_Block (Lo, Hi : Long_Float; Want, K : Positive) return Bracket
   is
      Per_Unit : constant array (1 .. 3) of Positive := [16, 128, 1024];
      Count    : Natural;
      Pick     : Bracket;
   begin
      for Steps of Per_Unit loop
         Count_Changes (Lo, Hi, Steps * Want, K, Count, Pick);
         if Count = Want then
            return Pick;
         elsif Count > Want then
            return (Found => False);
         end if;
      end loop;
      return (Found => False);
   end Scan_Block;

   function Zeta_Zero (N : Integer) return R.Result is
      A, B   : Integer;
      Ga, Gb : Long_Float;
      Dummy  : Long_Float;
   begin
      if N < 1 or else N > Max_Zero then
         return R.Fail (Bad ("n", "must satisfy 1 <= n <= 10000"));
      end if;
      A := N - 2;
      Ga := Gram_F64 (A);
      while A > -1 and then not Good_Gram (A, Dummy) loop
         A := A - 1;
         Ga := Gram_F64 (A);
      end loop;
      B := N - 1;
      loop
         declare
            Ok : constant Boolean := Good_Gram (B, Gb);
         begin
            exit when Ok or else B >= Max_Gram;
         end;
         B := B + 1;
      end loop;
      declare
         Want      : constant Integer := B - A;
         K         : constant Integer := N - A - 1;
         Bad_Count : constant Error :=
           No_Convergence_Error
             ("the sign changes of Z in the Gram block do not agree with n");
      begin
         if B > Max_Gram or else K > Want or else K < 1 or else Want < 1 then
            return R.Fail (Bad_Count);
         end if;
         declare
            Br : constant Bracket := Scan_Block (Ga, Gb, Want, K);
         begin
            if not Br.Found then
               return R.Fail (Bad_Count);
            end if;
            return To_Result (Refine (Br.Lo, Br.Hi));
         end;
      end;
   end Zeta_Zero;

   function Stieltjes_Gamma (K : Integer) return R.Result is
   begin
      if K < 0 or else K > 20 then
         return R.Fail (Bad ("k", "must satisfy 0 <= k <= 20"));
      end if;
      return To_Result (Stieltjes (K));
   end Stieltjes_Gamma;

   --  Dirichlet characters ------------------------------------------------

   subtype Wide is Long_Long_Integer;

   function Gcd (A, B : Wide) return Wide;

   function Gcd (A, B : Wide) return Wide is
      X : Wide := A;
      Y : Wide := B;
      T : Wide;
   begin
      while Y /= 0 loop
         T := X mod Y;
         X := Y;
         Y := T;
      end loop;
      return X;
   end Gcd;

   function Lcm (A, B : Wide) return Wide
   is (A / Gcd (A, B) * B);

   function Pow_Mod (G, E, Md : Wide) return Wide;

   function Pow_Mod (G, E, Md : Wide) return Wide is
      Res : Wide := 1;
      Bs  : Wide := G mod Md;
      Ex  : Wide := E;
   begin
      while Ex > 0 loop
         if Ex mod 2 = 1 then
            Res := Res * Bs mod Md;
         end if;
         Bs := Bs * Bs mod Md;
         Ex := Ex / 2;
      end loop;
      return Res;
   end Pow_Mod;

   function Is_Root (G, P : Wide) return Boolean;

   function Is_Root (G, P : Wide) return Boolean is
   begin
      if G mod P = 0 or else Pow_Mod (G, P - 1, P * P) = 1 then
         return False;
      end if;
      for D in 2 .. P - 1 loop
         if (P - 1) mod D = 0 and then Pow_Mod (G, (P - 1) / D, P) = 1 then
            return False;
         end if;
      end loop;
      return True;
   end Is_Root;

   --  The smallest g that is a primitive root modulo p^2.
   function Primitive_Root (P : Natural) return Natural;

   function Primitive_Root (P : Natural) return Natural is
   begin
      for G in 2 .. Wide (P) * Wide (P) - 1 loop
         if Is_Root (G, Wide (P)) then
            return Natural (G);
         end if;
      end loop;
      return 2;
   end Primitive_Root;

   function Part_Den (P, E, Pe : Natural) return Wide;

   function Part_Den (P, E, Pe : Natural) return Wide is
   begin
      if P = 2 and then E = 1 then
         return 1;
      elsif P = 2 and then E = 2 then
         return 2;
      elsif P = 2 then
         return 2**(E - 2);
      end if;
      return Wide (Pe / P * (P - 1));
   end Part_Den;

   procedure Add_Part
     (Chi : in out Dirichlet_Character; P, E, Pe, N : Natural);

   procedure Add_Part (Chi : in out Dirichlet_Character; P, E, Pe, N : Natural)
   is
   begin
      Chi.Count := Chi.Count + 1;
      Chi.Parts (Chi.Count) :=
        (P  => P,
         E  => E,
         Pe => Pe,
         G  => (if P = 2 then 0 else Primitive_Root (P)),
         N  => N mod Pe);
      Chi.Den := Lcm (Chi.Den, Part_Den (P, E, Pe));
   end Add_Part;

   function Make_Character (Q, N : Integer) return Character_Result is
      Chi  : Dirichlet_Character;
      Rest : Natural;
      P    : Natural := 2;
   begin
      if Q < 1 or else Q > 1000 then
         return
           (Ok => False, Failure => Bad ("q", "must satisfy 1 <= q <= 1000"));
      elsif N < 1 or else Gcd (Wide (N), Wide (Q)) /= 1 then
         return
           (Ok      => False,
            Failure => Bad ("n", "must satisfy n >= 1 and gcd(n, q) = 1"));
      end if;
      Chi.Q := Q;
      Chi.N := N mod Q;
      Rest := Q;
      while Rest > 1 loop
         if Rest mod P = 0 then
            declare
               E  : Natural := 0;
               Pe : Natural := 1;
            begin
               while Rest mod P = 0 loop
                  Rest := Rest / P;
                  E := E + 1;
                  Pe := Pe * P;
               end loop;
               Add_Part (Chi, P, E, Pe, N);
            end;
         end if;
         P := P + 1;
      end loop;
      return (Ok => True, Chi => Chi);
   end Make_Character;

   --  (delta, a) with x = (-1)^delta 5^a modulo 2^e.
   procedure Split2 (X, E, Pe : Natural; Sign, A : out Natural);

   procedure Split2 (X, E, Pe : Natural; Sign, A : out Natural) is
   begin
      Sign := 0;
      A := 0;
      for Dl in 0 .. 1 loop
         declare
            Y : constant Natural := (if Dl = 0 then X else Pe - X);
            V : Natural := 1;
         begin
            for K in 0 .. 2**(E - 2) - 1 loop
               if V = Y then
                  Sign := Dl;
                  A := K;
                  return;
               end if;
               V := V * 5 mod Pe;
            end loop;
         end;
      end loop;
   end Split2;

   --  The discrete logarithm of x to the base g modulo pe.
   function Dlog (X, G, Pe, Phi : Natural) return Natural;

   function Dlog (X, G, Pe, Phi : Natural) return Natural is
      V : Natural := 1;
   begin
      for K in 0 .. Phi - 1 loop
         if V = X mod Pe then
            return K;
         end if;
         V := V * G mod Pe;
      end loop;
      return 0;
   end Dlog;

   --  The numerator of the phase of chi(m) over Den for one prime power.
   function Part_Phase (Pt : Part; Den : Wide; M : Natural) return Wide;

   function Part_Phase (Pt : Part; Den : Wide; M : Natural) return Wide is
      Mi : constant Natural := M mod Pt.Pe;
   begin
      if Pt.P = 2 then
         if Pt.E = 2 and then Mi = 3 and then Pt.N = 3 then
            return Den / 2;
         elsif Pt.E >= 3 then
            declare
               Da, A, Db, B : Natural;
               M2           : constant Wide := 2**(Pt.E - 2);
            begin
               Split2 (Mi, Pt.E, Pt.Pe, Da, A);
               Split2 (Pt.N, Pt.E, Pt.Pe, Db, B);
               return
                 (if Da = 1 and then Db = 1 then Den / 2 else 0)
                 + Wide (A) * Wide (B) mod M2 * (Den / M2);
            end;
         end if;
         return 0;
      end if;
      declare
         Phi : constant Natural := Pt.Pe / Pt.P * (Pt.P - 1);
         A   : constant Natural := Dlog (Mi, Pt.G, Pt.Pe, Phi);
         B   : constant Natural := Dlog (Pt.N, Pt.G, Pt.Pe, Phi);
      begin
         return Wide (A) * Wide (B) mod Wide (Phi) * (Den / Wide (Phi));
      end;
   end Part_Phase;

   --  The numerator of the phase of chi(m) over Den, or -1 for gcd > 1.
   function Phase (Chi : Dirichlet_Character; M : Natural) return Wide;

   function Phase (Chi : Dirichlet_Character; M : Natural) return Wide is
      Num : Wide := 0;
   begin
      if Gcd (Wide (M), Wide (Chi.Q)) /= 1 then
         return -1;
      end if;
      for I in 1 .. Chi.Count loop
         Num := Num + Part_Phase (Chi.Parts (I), Chi.Den, M);
      end loop;
      return Num mod Chi.Den;
   end Phase;

   function Value64 (Chi : Dirichlet_Character; M : Natural) return Cx;

   function Value64 (Chi : Dirichlet_Character; M : Natural) return Cx is
      Num : constant Wide := Phase (Chi, M);
   begin
      if Num < 0 then
         return Zero;
      elsif (4 * Num) mod Chi.Den = 0 then
         case 4 * Num / Chi.Den is
            when 0      =>
               return (1.0, 0.0);

            when 1      =>
               return (0.0, 1.0);

            when 2      =>
               return (-1.0, 0.0);

            when others =>
               return (0.0, -1.0);
         end case;
      end if;
      declare
         Ang : constant Long_Float :=
           2.0 * Pi * Long_Float (Num) / Long_Float (Chi.Den);
      begin
         return (Cos (Ang), Sin (Ang));
      end;
   end Value64;

   function Value
     (Chi : Dirichlet_Character; M : Integer) return Complex_Result
   is (To_Complex (Value64 (Chi, abs M mod Chi.Q)));

   function Is_Principal (Chi : Dirichlet_Character) return Boolean
   is (Chi.N mod Chi.Q = 1 mod Chi.Q);

   function Is_Even (Chi : Dirichlet_Character) return Boolean
   is (Phase (Chi, Chi.Q - 1) = 0);

   function Modulus (Chi : Dirichlet_Character) return Natural
   is (Chi.Q);

   function Part_Order (Pt : Part) return Wide;

   function Part_Order (Pt : Part) return Wide is
   begin
      if Pt.P = 2 and then Pt.E = 1 then
         return 1;
      elsif Pt.P = 2 and then Pt.E = 2 then
         return (if Pt.N = 3 then 2 else 1);
      elsif Pt.P = 2 then
         declare
            D, B : Natural;
            M2   : constant Wide := 2**(Pt.E - 2);
         begin
            Split2 (Pt.N, Pt.E, Pt.Pe, D, B);
            return Lcm (Wide (D) + 1, M2 / Gcd (M2, Wide (B)));
         end;
      end if;
      declare
         Phi : constant Natural := Pt.Pe / Pt.P * (Pt.P - 1);
         B   : constant Natural := Dlog (Pt.N, Pt.G, Pt.Pe, Phi);
      begin
         return Wide (Phi) / Gcd (Wide (Phi), Wide (B));
      end;
   end Part_Order;

   function Order (Chi : Dirichlet_Character) return Natural is
      Ord : Wide := 1;
   begin
      for I in 1 .. Chi.Count loop
         Ord := Lcm (Ord, Part_Order (Chi.Parts (I)));
      end loop;
      return Natural (Ord);
   end Order;

   function Trivial_On
     (Chi : Dirichlet_Character; D : Positive) return Boolean;

   function Trivial_On (Chi : Dirichlet_Character; D : Positive) return Boolean
   is
   begin
      for M in 1 .. Chi.Q loop
         if M mod D = 1 mod D and then Phase (Chi, M) > 0 then
            return False;
         end if;
      end loop;
      return True;
   end Trivial_On;

   function Conductor (Chi : Dirichlet_Character) return Natural is
   begin
      for D in 1 .. Chi.Q loop
         if Chi.Q mod D = 0 and then Trivial_On (Chi, D) then
            return D;
         end if;
      end loop;
      return Chi.Q;
   end Conductor;

   --  L(1, chi) = -(1/q) Sum chi(a) digamma(a/q), chi not principal.
   function L_At_One (Chi : Dirichlet_Character; Acc : out Cx) return Boolean;

   function L_At_One (Chi : Dirichlet_Character; Acc : out Cx) return Boolean
   is
      Q : constant Long_Float := Long_Float (Chi.Q);
   begin
      Acc := Zero;
      for A in 1 .. Chi.Q loop
         declare
            C : constant Cx := Value64 (Chi, A);
         begin
            if C /= Zero then
               declare
                  Dg : constant P64.R.Result :=
                    P64.Digamma (Long_Float (A) / Q);
               begin
                  if not Dg.Ok then
                     return False;
                  end if;
                  Acc.Rl := Acc.Rl - C.Rl * Dg.Value / Q;
                  Acc.Ig := Acc.Ig - C.Ig * Dg.Value / Q;
               end;
            end if;
         end;
      end loop;
      return True;
   end L_At_One;

   function Dirichlet_L
     (Re, Im : Real; Chi : Dirichlet_Character) return Complex_Result
   is
      Rr  : constant Long_Float := Long_Float (Re);
      Ii  : constant Long_Float := Long_Float (Im);
      Q   : constant Long_Float := Long_Float (Chi.Q);
      Acc : Cx := Zero;
   begin
      if not Finite (Re) then
         return Fail_Complex (Bad ("re", "must be finite"));
      elsif not Finite (Im) then
         return Fail_Complex (Bad ("im", "must be finite"));
      elsif not (Rr >= 0.0 and then Rr <= Max_Re_L) then
         return Fail_Complex (Bad ("re", "must satisfy 0 <= re <= 100"));
      elsif abs Ii > Max_Im_L then
         return Fail_Complex (Bad ("im", "must satisfy |im| <= 1000"));
      end if;
      if S_Is_Pole (Rr, Ii) then
         if Is_Principal (Chi) then
            return
              Fail_Complex
                (No_Value_Error
                   ("L(s, chi) has a pole at s = 1 "
                    & "for the principal character"));
         elsif not L_At_One (Chi, Acc) then
            return Fail_Complex (No_Value_Error ("digamma has no value"));
         end if;
         return To_Complex (Acc);
      end if;
      for A in 1 .. Chi.Q loop
         declare
            C : constant Cx := Value64 (Chi, A);
         begin
            if C /= Zero then
               declare
                  T : constant Cx :=
                    Cmul (C, Hurwitz_Em ((Rr, Ii), Long_Float (A) / Q));
               begin
                  Acc.Rl := Acc.Rl + T.Rl;
                  Acc.Ig := Acc.Ig + T.Ig;
               end;
            end if;
         end;
      end loop;
      declare
         Lq : constant Long_Float := Log (Q);
         F  : constant Cx :=
           (Exp (-Rr * Lq) * Cos (Ii * Lq), -Exp (-Rr * Lq) * Sin (Ii * Lq));
      begin
         return To_Complex (Cmul (F, Acc));
      end;
   end Dirichlet_L;

end Ricemath_Special.Zeta_Complex;
