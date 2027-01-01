with Ada.Numerics.Long_Elementary_Functions;
with Interfaces.C;
with Ricemath_Special.Extended;
with Ricemath_Special.Uncertain_C;

package body Ricemath_Special.Bessel
  with SPARK_Mode => Off
is
   --  Float arithmetic is done in Long_Float, as the Rust module does.
   use Ada.Numerics.Long_Elementary_Functions;

   Pi           : constant Long_Float := Ada.Numerics.Pi;
   Euler_Gamma  : constant Long_Float := 0.577_215_664_901_532_9;
   Series_Limit : constant Long_Float := 25.0;
   Failed       : exception;
   --  Raised inside this body only when an asymptotic series does not
   --  converge. It is turned into a No_Convergence value.

   type Dd is record
      Hi, Lo : Long_Float;
   end record;

   function Quick (A, B : Long_Float) return Dd
   is (A + B, B - ((A + B) - A));
   function Sum_Error (A, B, S, V : Long_Float) return Dd
   is (S, (A - (S - V)) + (B - V));
   function Two_Sum (A, B : Long_Float) return Dd
   is (Sum_Error (A, B, A + B, (A + B) - A));
   function Hi_Part (X : Long_Float) return Long_Float
   is (134_217_729.0 * X - (134_217_729.0 * X - X));
   function Prod_Error (P, Ah, Al, Bh, Bl : Long_Float) return Dd
   is (P, ((Ah * Bh - P) + Ah * Bl + Al * Bh) + Al * Bl);
   function Two_Prod (A, B : Long_Float) return Dd
   is (Prod_Error
         (A * B, Hi_Part (A), A - Hi_Part (A), Hi_Part (B), B - Hi_Part (B)));
   function Add (A, B : Dd) return Dd
   is (declare
         S : constant Dd := Two_Sum (A.Hi, B.Hi);
         T : constant Dd := Two_Sum (A.Lo, B.Lo);
         U : constant Dd := Quick (S.Hi, S.Lo + T.Hi);
       begin
         Quick (U.Hi, U.Lo + T.Lo));
   function Mul (A, B : Dd) return Dd
   is (declare
         P : constant Dd := Two_Prod (A.Hi, B.Hi);
       begin
         Quick (P.Hi, P.Lo + (A.Hi * B.Lo + A.Lo * B.Hi)));
   function Div (A : Dd; D : Long_Float) return Dd
   is (declare
         Q : constant Long_Float := A.Hi / D;
         P : constant Dd := Two_Prod (Q, D);
       begin
         Quick (Q, (((A.Hi - P.Hi) - P.Lo) + A.Lo) / D));

   function Neg (A : Dd) return Dd
   is ((-A.Hi, -A.Lo));
   function Val (A : Dd) return Long_Float
   is (A.Hi + A.Lo);

   function First_Term (N : Natural; H : Long_Float) return Dd;
   function First_Term (N : Natural; H : Long_Float) return Dd is
      T : Dd := (1.0, 0.0);
   begin
      for J in 1 .. N loop
         T := Div (Mul (T, (H, 0.0)), Long_Float (J));
         if abs T.Hi < 1.0e-300 then
            return (0.0, 0.0);
         end if;
      end loop;
      return T;
   end First_Term;

   function Series
     (N : Natural; X : Long_Float; Alt : Boolean; T : Dd) return Long_Float;
   function Series
     (N : Natural; X : Long_Float; Alt : Boolean; T : Dd) return Long_Float
   is
      H    : constant Long_Float := X * 0.5;
      Q    : constant Dd := Two_Prod (H, H);
      Nf   : constant Long_Float := Long_Float (N);
      Term : Dd := T;
      Sum  : Dd := T;
      Big  : Long_Float := abs T.Hi;
      Kf   : Long_Float;
   begin
      for K in 1 .. 399 loop
         Kf := Long_Float (K);
         Term := Div (Mul (Term, Q), Kf * (Nf + Kf));
         if Alt then
            Term := Neg (Term);
         end if;
         Sum := Add (Sum, Term);
         Big := Long_Float'Max (Big, abs Term.Hi);
         exit when Kf > H and then abs Term.Hi <= 1.0e-34 * Big;
      end loop;
      return Val (Sum);
   end Series;

   procedure Y01_Series (X : Long_Float; Y0, Y1 : out Long_Float);
   procedure Y01_Series (X : Long_Float; Y0, Y1 : out Long_Float) is
      H      : constant Long_Float := X * 0.5;
      Q      : constant Dd := Two_Prod (H, H);
      Lg     : constant Long_Float := Log (H) + Euler_Gamma;
      T0     : Dd := (1.0, 0.0);
      J0     : Dd := (1.0, 0.0);
      S0     : Dd := (0.0, 0.0);
      Hk     : Dd := (0.0, 0.0);
      U      : Dd := (H, 0.0);
      J1     : Dd := (H, 0.0);
      S1     : Dd := (0.0, 0.0);
      Ha     : Dd := (0.0, 0.0);
      Hb     : Dd := (1.0, 0.0);
      Big    : Long_Float := 1.0;
      Kf     : Long_Float;
      Two_Pi : constant Long_Float := 2.0 / Pi;
   begin
      S1 := Add (S1, Mul (Add (Ha, Hb), U));
      for K in 1 .. 399 loop
         Kf := Long_Float (K);
         T0 := Neg (Div (Mul (T0, Q), Kf * Kf));
         Hk := Add (Hk, Div ((1.0, 0.0), Kf));
         S0 := Add (S0, Mul (Hk, T0));
         J0 := Add (J0, T0);
         U := Neg (Div (Mul (U, Q), Kf * (Kf + 1.0)));
         Ha := Hb;
         Hb := Add (Hb, Div ((1.0, 0.0), Kf + 1.0));
         S1 := Add (S1, Mul (Add (Ha, Hb), U));
         J1 := Add (J1, U);
         Big := Long_Float'Max (Big, Long_Float'Max (abs T0.Hi, abs U.Hi));
         exit when
           Kf > H
           and then Long_Float'Max (abs T0.Hi, abs U.Hi) <= 1.0e-34 * Big;
      end loop;
      Y0 := Two_Pi * (Lg * Val (J0) - Val (S0));
      Y1 := Two_Pi * (Lg * Val (J1) - 1.0 / X) - (1.0 / Pi) * Val (S1);
   end Y01_Series;

   procedure Hankel_Sums
     (N : Natural; X : Long_Float; P, Q, A : out Long_Float);
   procedure Hankel_Sums
     (N : Natural; X : Long_Float; P, Q, A : out Long_Float)
   is
      Mu   : constant Long_Float := 4.0 * Long_Float (N) * Long_Float (N);
      T    : Long_Float := 1.0;
      Next : Long_Float;
      Kf   : Long_Float;
   begin
      P := 1.0;
      Q := 0.0;
      A := 1.0;
      for K in 1 .. 399 loop
         Kf := Long_Float (K);
         Next :=
           T * (Mu - (2.0 * Kf - 1.0) * (2.0 * Kf - 1.0)) / (8.0 * Kf * X);
         if K > N + 1 and then abs Next > abs T then
            if abs T > 1.0e-16 then
               raise Failed;
            end if;
            exit;
         end if;
         T := Next;
         case K mod 4 is
            when 1      =>
               Q := Q + T;

            when 2      =>
               P := P - T;

            when 3      =>
               Q := Q - T;

            when others =>
               P := P + T;
         end case;
         A := A + (if K mod 2 = 0 then T else -T);
         exit when abs T < 1.0e-18;
      end loop;
   end Hankel_Sums;

   procedure Jy_Hankel (N : Natural; X : Long_Float; J, Y : out Long_Float);
   procedure Jy_Hankel (N : Natural; X : Long_Float; J, Y : out Long_Float) is
      P, Q, A             : Long_Float;
      C                   : constant Long_Float := Cos (X);
      S                   : constant Long_Float := Sin (X);
      R                   : constant Long_Float := Sqrt (0.5);
      Cp, Sp              : Long_Float;
      Cos_Chi, Sin_Chi, F : Long_Float;
   begin
      Hankel_Sums (N, X, P, Q, A);
      case N mod 4 is
         when 0      =>
            Cp := 1.0;
            Sp := 1.0;

         when 1      =>
            Cp := -1.0;
            Sp := 1.0;

         when 2      =>
            Cp := -1.0;
            Sp := -1.0;

         when others =>
            Cp := 1.0;
            Sp := -1.0;
      end case;
      Cos_Chi := R * (C * Cp + S * Sp);
      Sin_Chi := R * (S * Cp - C * Sp);
      F := Sqrt (2.0 / (Pi * X));
      J := F * (P * Cos_Chi - Q * Sin_Chi);
      Y := F * (P * Sin_Chi + Q * Cos_Chi);
   end Jy_Hankel;

   function I_Hankel (N : Natural; X : Long_Float) return Long_Float;
   function I_Hankel (N : Natural; X : Long_Float) return Long_Float is
      P, Q, A : Long_Float;
   begin
      Hankel_Sums (N, X, P, Q, A);
      return A / Sqrt (2.0 * Pi * X);
   end I_Hankel;

   function K_Scaled01 (Order1 : Boolean; X : Long_Float) return Long_Float;
   function K_Scaled01 (Order1 : Boolean; X : Long_Float) return Long_Float is
      H          : constant Long_Float :=
        Long_Float'Min (0.5 / Sqrt (X), 0.25);
      Sum        : Long_Float := 0.5;
      Prev       : Long_Float := Long_Float'Last;
      T, S, Term : Long_Float;
   begin
      for K in 1 .. 99_999 loop
         T := Long_Float (K) * H;
         exit when T > 709.0;
         S := Sinh (0.5 * T);
         Term := Exp (-2.0 * X * S * S);
         if Order1 then
            Term := Term * Cosh (T);
         end if;
         Sum := Sum + Term;
         exit when Term < Prev and then Term <= 1.0e-20 * Sum;
         Prev := Term;
      end loop;
      return Sum * H;
   end K_Scaled01;

   function J_Pos (N : Natural; X : Long_Float) return Long_Float;
   function J_Pos (N : Natural; X : Long_Float) return Long_Float is
      J, Y : Long_Float;
   begin
      if X <= 0.0 then
         return (if N = 0 then 1.0 else 0.0);
      elsif X <= Series_Limit then
         return Series (N, X, True, First_Term (N, 0.5 * X));
      end if;
      Jy_Hankel (N, X, J, Y);
      return J;
   end J_Pos;

   function Y_Pos (N : Natural; X : Long_Float) return Long_Float;
   function Y_Pos (N : Natural; X : Long_Float) return Long_Float is
      Y0, Y1, J : Long_Float;
   begin
      if X <= Series_Limit then
         Y01_Series (X, Y0, Y1);
         return (if N = 0 then Y0 else Y1);
      end if;
      Jy_Hankel (N, X, J, Y0);
      return Y0;
   end Y_Pos;

   function I_Scaled (N : Natural; X : Long_Float) return Long_Float;
   function I_Scaled (N : Natural; X : Long_Float) return Long_Float is
   begin
      if X <= Series_Limit then
         return Series (N, X, False, First_Term (N, 0.5 * X)) * Exp (-X);
      end if;
      return I_Hankel (N, X);
   end I_Scaled;

   Overflow : constant String :=
     "the result is not a finite value of the type";

   function Finish (V : Long_Float) return R.Result;
   function Finish (V : Long_Float) return R.Result is
   begin
      if not (abs V <= Long_Float (Real'Last)) then
         return R.Fail (No_Value_Error (Overflow));
      end if;
      return R.Success (Real (V));
   end Finish;

   function Bad_X (X : Real) return Boolean
   is (not (abs X <= Real'Last));

   function Not_Finite return R.Result
   is (R.Fail (Invalid_Input_Error ("x", "must be finite")));

   function No_Conv return R.Result
   is (R.Fail
         (No_Convergence_Error ("the asymptotic series did not converge")));

   function J_Eval (N : Natural; X : Real) return R.Result;
   function J_Eval (N : Natural; X : Real) return R.Result is
      Xf : constant Long_Float := Long_Float (X);
      V  : Long_Float;
   begin
      if Bad_X (X) then
         return Not_Finite;
      end if;
      V := J_Pos (N, abs Xf);
      return Finish ((if N = 1 and then Xf < 0.0 then -V else V));
   exception
      when Failed =>
         return No_Conv;
   end J_Eval;

   function Open_Positive (X : Real; Fail : out R.Result) return Boolean;
   function Open_Positive (X : Real; Fail : out R.Result) return Boolean is
   begin
      if not (abs X <= Real'Last) or else X < 0.0 then
         Fail :=
           R.Fail (Invalid_Input_Error ("x", "must be finite and at least 0"));
         return False;
      elsif X = 0.0 then
         Fail :=
           R.Fail (No_Value_Error ("the argument is a pole of the function"));
         return False;
      end if;
      Fail := R.Success (0.0);
      return True;
   end Open_Positive;

   function Y_Eval (N : Natural; X : Real) return R.Result;
   function Y_Eval (N : Natural; X : Real) return R.Result is
      Fail : R.Result;
   begin
      if not Open_Positive (X, Fail) then
         return Fail;
      end if;
      return Finish (Y_Pos (N, Long_Float (X)));
   exception
      when Failed =>
         return No_Conv;
   end Y_Eval;

   function I_Eval (N : Natural; X : Real; Scaled : Boolean) return R.Result;
   function I_Eval (N : Natural; X : Real; Scaled : Boolean) return R.Result is
      Xf : constant Long_Float := abs Long_Float (X);
      V  : Long_Float;
      H  : Long_Float;
   begin
      if Bad_X (X) then
         return Not_Finite;
      end if;
      if Xf <= 0.0 then
         V := (if N = 0 then 1.0 else 0.0);
      else
         V := I_Scaled (N, Xf);
         if not Scaled then
            H := Exp (0.5 * Xf);
            V := V * H * H;
         end if;
      end if;
      return Finish ((if N = 1 and then X < 0.0 then -V else V));
   exception
      when Failed =>
         return No_Conv;
   end I_Eval;

   function K_Eval (N : Natural; X : Real; Scaled : Boolean) return R.Result;
   function K_Eval (N : Natural; X : Real; Scaled : Boolean) return R.Result is
      Fail : R.Result;
      Xf   : Long_Float;
      S    : Long_Float;
   begin
      if not Open_Positive (X, Fail) then
         return Fail;
      end if;
      Xf := Long_Float (X);
      S := K_Scaled01 (N = 1, Xf);
      return Finish ((if Scaled then S else S * Exp (-Xf)));
   end K_Eval;

   ---------------------------------------------------------------------
   --  Recurrences, spherical functions and all-orders fills.

   Rescale_Bits : constant := 500;
   Max_Order    : constant := 100_000;

   type Pair is record
      V : Long_Float;
      R : Integer;
   end record;
   type Pair2 is array (0 .. 1) of Pair;

   function Floor_Int (V : Long_Float) return Long_Long_Integer
   is (Long_Long_Integer (Long_Float'Floor (V)));

   function J_Forward_Limit (X : Long_Float) return Long_Float
   is (X - 3.0 * (X**(1.0 / 3.0)));

   function Forward
     (N : Long_Long_Integer; X, Y0, Y1, Shift, Sign : Long_Float)
      return Long_Float;
   function Forward
     (N : Long_Long_Integer; X, Y0, Y1, Shift, Sign : Long_Float)
      return Long_Float
   is
      Prev : Long_Float := Y0;
      Cur  : Long_Float := Y1;
      Nxt  : Long_Float;
   begin
      if N = 0 then
         return Y0;
      end if;
      for K in 1 .. N - 1 loop
         Nxt := ((2.0 * Long_Float (K) + Shift) / X) * Cur + Sign * Prev;
         Prev := Cur;
         Cur := Nxt;
         exit when not (abs Cur <= Long_Float'Last);
      end loop;
      return Cur;
   end Forward;

   generic
      with procedure Sink (K : Long_Long_Integer; V : Long_Float; R : Integer);
   procedure Miller
     (X           : Long_Float;
      Top, Kref   : Long_Long_Integer;
      Shift, Sign : Long_Float;
      Refs        : out Pair2);
   --  Backward recurrence from Top down to Kref, with rescaling.

   procedure Miller
     (X           : Long_Float;
      Top, Kref   : Long_Long_Integer;
      Shift, Sign : Long_Float;
      Refs        : out Pair2)
   is
      Nxt   : Long_Float := 0.0;
      Cur   : Long_Float := 1.0;
      R     : Integer := 0;
      K     : Long_Long_Integer := Top;
      Lower : Long_Float;
      F     : Long_Float;
   begin
      Refs := [others => (0.0, 0)];
      loop
         Sink (K, Cur, R);
         if K = Kref + 1 then
            Refs (1) := (Cur, R);
         end if;
         if K = Kref then
            Refs (0) := (Cur, R);
            exit;
         end if;
         Lower := ((2.0 * Long_Float (K) + Shift) / X) * Cur + Sign * Nxt;
         Nxt := Cur;
         Cur := Lower;
         K := K - 1;
         if abs Cur > 1.0e250 then
            F := Long_Float'Scaling (1.0, -Rescale_Bits);
            Cur := Cur * F;
            Nxt := Nxt * F;
            R := R + 1;
         end if;
      end loop;
   end Miller;

   procedure Null_Sink (K : Long_Long_Integer; V : Long_Float; R : Integer)
   is null;
   procedure Miller_Plain is new Miller (Null_Sink);

   type Norm_T is record
      Scale : Long_Float;
      R_Ref : Integer;
   end record;

   function Make_Norm (Refs : Pair2; T0, T1 : Long_Float) return Norm_T;
   function Make_Norm (Refs : Pair2; T0, T1 : Long_Float) return Norm_T is
      Pick : constant Natural := (if abs T1 > abs T0 then 1 else 0);
      T    : constant Long_Float := (if Pick = 1 then T1 else T0);
   begin
      return (Scale => T / Refs (Pick).V, R_Ref => Refs (Pick).R);
   end Make_Norm;

   function Apply (Nm : Norm_T; V : Long_Float; R : Integer) return Long_Float
   is (Long_Float'Scaling (V * Nm.Scale, Rescale_Bits * (R - Nm.R_Ref)));

   function Start
     (N : Long_Long_Integer; X : Long_Float; Wide : Boolean)
      return Long_Long_Integer;
   function Start
     (N : Long_Long_Integer; X : Long_Float; Wide : Boolean)
      return Long_Long_Integer
   is
      Reach : constant Long_Float := (if Wide then Sqrt (80.0 * X) else X);
      M     : constant Long_Float :=
        Long_Float'Min
          (Long_Float'Max (Long_Float (N), Long_Float'Ceiling (Reach)), 4.0e9);
   begin
      return
        Floor_Int (M) + 60 + Floor_Int (Long_Float'Ceiling (Sqrt (40.0 * M)));
   end Start;

   function Sph_Series (N : Natural; X : Long_Float) return Long_Float;
   function Sph_Series (N : Natural; X : Long_Float) return Long_Float is
      T    : Long_Float := 1.0;
      Term : Long_Float;
      Sum  : Long_Float;
      Nf   : constant Long_Float := Long_Float (N);
      Kf   : Long_Float;
   begin
      for J in 1 .. N loop
         T := T * (X / (2.0 * Long_Float (J) + 1.0));
      end loop;
      Term := T;
      Sum := T;
      for K in 1 .. 59 loop
         Kf := Long_Float (K);
         Term := Term * (-0.5 * X * X / (Kf * (2.0 * Nf + 2.0 * Kf + 1.0)));
         Sum := Sum + Term;
         exit when abs Term <= 1.0e-18 * abs Sum;
      end loop;
      return Sum;
   end Sph_Series;

   function Sph_J_Pos (N : Natural; X : Long_Float) return Long_Float;
   function Sph_J_Pos (N : Natural; X : Long_Float) return Long_Float is
      Hit_V        : Long_Float := 0.0;
      Hit_R        : Integer := 0;
      Refs         : Pair2;
      S, C, J0, J1 : Long_Float;

      procedure Sink (K : Long_Long_Integer; V : Long_Float; R : Integer);
      procedure Sink (K : Long_Long_Integer; V : Long_Float; R : Integer) is
      begin
         if K = Long_Long_Integer (N) then
            Hit_V := V;
            Hit_R := R;
         end if;
      end Sink;
      procedure Run is new Miller (Sink);
   begin
      if X <= 0.0 then
         return (if N = 0 then 1.0 else 0.0);
      elsif X <= 2.0 then
         return Sph_Series (N, X);
      end if;
      S := Sin (X);
      C := Cos (X);
      J0 := S / X;
      J1 := S / (X * X) - C / X;
      if Long_Float (N) <= J_Forward_Limit (X) or else N < 2 then
         return Forward (Long_Long_Integer (N), X, J0, J1, 1.0, -1.0);
      end if;
      Run (X, Start (Long_Long_Integer (N), X, False), 0, 1.0, -1.0, Refs);
      return Apply (Make_Norm (Refs, J0, J1), Hit_V, Hit_R);
   end Sph_J_Pos;

   function Sph_Y_Pos (N : Natural; X : Long_Float) return Long_Float;
   function Sph_Y_Pos (N : Natural; X : Long_Float) return Long_Float is
      S : constant Long_Float := Sin (X);
      C : constant Long_Float := Cos (X);
   begin
      return
        Forward
          (Long_Long_Integer (N), X, -C / X, -C / (X * X) - S / X, 1.0, -1.0);
   end Sph_Y_Pos;

   function Order_Too_Large return R.Result
   is (R.Fail (Invalid_Input_Error ("n", "n must be at most 100000")));

   function Spherical_Bessel_J (N : Natural; X : Real) return R.Result is
      Xf : Long_Float;
      V  : Long_Float;
   begin
      if N > Max_Order then
         return Order_Too_Large;
      elsif Bad_X (X) then
         return Not_Finite;
      end if;
      Xf := Long_Float (X);
      V := Sph_J_Pos (N, abs Xf);
      return Finish ((if Xf < 0.0 and then N mod 2 = 1 then -V else V));
   end Spherical_Bessel_J;

   function Spherical_Bessel_Y (N : Natural; X : Real) return R.Result is
      Fail : R.Result;
   begin
      if N > Max_Order then
         return Order_Too_Large;
      elsif not Open_Positive (X, Fail) then
         return Fail;
      end if;
      return Finish (Sph_Y_Pos (N, Long_Float (X)));
   end Spherical_Bessel_Y;

   --  All orders in one call.

   function Check_Fill
     (X : Real; Len : Natural; Status : out R.Result) return Boolean;
   function Check_Fill
     (X : Real; Len : Natural; Status : out R.Result) return Boolean is
   begin
      Status := R.Success (0.0);
      if Len > Max_Order + 1 then
         Status :=
           R.Fail (Invalid_Input_Error ("out", "at most 100001 orders"));
         return False;
      elsif Bad_X (X) then
         Status := Not_Finite;
         return False;
      end if;
      return True;
   end Check_Fill;

   procedure Put
     (Values : in out Real_Array;
      I      : Integer;
      V      : Long_Float;
      Status : in out R.Result);
   procedure Put
     (Values : in out Real_Array;
      I      : Integer;
      V      : Long_Float;
      Status : in out R.Result)
   is
      F : constant R.Result := Finish (V);
   begin
      if F.Ok then
         Values (I) := F.Value;
      else
         Status := F;
      end if;
   end Put;

   procedure Fill_Series
     (X      : Long_Float;
      Values : in out Real_Array;
      Alt    : Boolean;
      Scale  : Long_Float;
      Status : in out R.Result);
   procedure Fill_Series
     (X      : Long_Float;
      Values : in out Real_Array;
      Alt    : Boolean;
      Scale  : Long_Float;
      Status : in out R.Result)
   is
      H : constant Long_Float := 0.5 * X;
      T : Dd := (1.0, 0.0);
      K : Natural;
   begin
      for I in Values'Range loop
         K := I - Values'First;
         if K > 0 then
            T := Div (Mul (T, (H, 0.0)), Long_Float (K));
         end if;
         Put (Values, I, Series (K, X, Alt, T) * Scale, Status);
         exit when not Status.Ok;
      end loop;
   end Fill_Series;

   procedure Fill_Backward
     (X          : Long_Float;
      Values     : in out Real_Array;
      From, Kref : Long_Long_Integer;
      Sign       : Long_Float;
      T0, T1     : Long_Float;
      Status     : in out R.Result);
   procedure Fill_Backward
     (X          : Long_Float;
      Values     : in out Real_Array;
      From, Kref : Long_Long_Integer;
      Sign       : Long_Float;
      T0, T1     : Long_Float;
      Status     : in out R.Result)
   is
      Last : constant Long_Long_Integer :=
        Long_Long_Integer'Max (0, Long_Long_Integer (Values'Length) - 1);
      Top  : constant Long_Long_Integer := Start (Last, X, Sign > 0.0);
      Refs : Pair2;
      Nm   : Norm_T;

      procedure Sink (K : Long_Long_Integer; V : Long_Float; R : Integer);
      procedure Sink (K : Long_Long_Integer; V : Long_Float; R : Integer) is
      begin
         if K >= From
           and then K <= Last
           and then Long_Long_Integer (Values'Length) > K
         then
            Put (Values, Values'First + Integer (K), Apply (Nm, V, R), Status);
         end if;
      end Sink;
      procedure Run is new Miller (Sink);
   begin
      Miller_Plain (X, Top, Kref, 0.0, Sign, Refs);
      Nm := Make_Norm (Refs, T0, T1);
      Run (X, Top, Kref, 0.0, Sign, Refs);
   end Fill_Backward;

   procedure Negate_Odd (Values : in out Real_Array);
   procedure Negate_Odd (Values : in out Real_Array) is
   begin
      for I in Values'Range loop
         if (I - Values'First) mod 2 = 1 then
            Values (I) := -Values (I);
         end if;
      end loop;
   end Negate_Odd;

   function Exp_Up (V, X : Long_Float) return Long_Float;
   function Exp_Up (V, X : Long_Float) return Long_Float is
      H : constant Long_Float := Exp (0.5 * X);
   begin
      return V * H * H;
   end Exp_Up;

   procedure Recur_Fill
     (X           : Long_Float;
      Values      : in out Real_Array;
      Y0, Y1      : Long_Float;
      Shift, Sign : Long_Float;
      Post        : Long_Float;
      Status      : in out R.Result);
   procedure Recur_Fill
     (X           : Long_Float;
      Values      : in out Real_Array;
      Y0, Y1      : Long_Float;
      Shift, Sign : Long_Float;
      Post        : Long_Float;
      Status      : in out R.Result)
   is
      Prev : Long_Float := Y0;
      Cur  : Long_Float := Y1;
      Nxt  : Long_Float;
      V    : Long_Float;
      K    : Natural;
   begin
      for I in Values'Range loop
         K := I - Values'First;
         if K = 0 then
            V := Prev;
         elsif K = 1 then
            V := Cur;
         else
            Nxt :=
              ((2.0 * Long_Float (K - 1) + Shift) / X) * Cur + Sign * Prev;
            Prev := Cur;
            Cur := Nxt;
            V := Nxt;
         end if;
         Put (Values, I, V * Post, Status);
         exit when not Status.Ok;
      end loop;
   end Recur_Fill;

   procedure Bessel_J_Fill
     (X : Real; Values : out Real_Array; Status : out R.Result)
   is
      Xf                           : constant Long_Float := Long_Float (X);
      Ax                           : constant Long_Float := abs Xf;
      J0, J1, Y, Prev, Cur, Nxt, V : Long_Float;
      Kf, Len                      : Long_Long_Integer;
   begin
      Values := [others => 0.0];
      if not Check_Fill (X, Values'Length, Status) then
         return;
      end if;
      Len := Long_Long_Integer (Values'Length);
      if Ax <= Series_Limit then
         Fill_Series (Ax, Values, True, 1.0, Status);
      else
         Jy_Hankel (0, Ax, J0, Y);
         Jy_Hankel (1, Ax, J1, Y);
         Kf := Floor_Int (Long_Float'Floor (J_Forward_Limit (Ax)));
         Prev := J0;
         Cur := J1;
         for K in 0 .. Long_Long_Integer'Min (Len, Kf + 2) - 1 loop
            if K = 0 then
               V := J0;
            elsif K = 1 then
               V := J1;
            else
               Nxt := (2.0 * Long_Float (K - 1) / Ax) * Cur - Prev;
               Prev := Cur;
               Cur := Nxt;
               V := Nxt;
            end if;
            Put (Values, Values'First + Integer (K), V, Status);
            exit when not Status.Ok;
         end loop;
         if Status.Ok and then Len - 1 > Kf + 1 then
            Fill_Backward
              (Ax,
               Values,
               Kf + 2,
               Kf,
               -1.0,
               Forward (Kf, Ax, J0, J1, 0.0, -1.0),
               Forward (Kf + 1, Ax, J0, J1, 0.0, -1.0),
               Status);
         end if;
      end if;
      if Status.Ok and then Xf < 0.0 then
         Negate_Odd (Values);
      end if;
   exception
      when Failed =>
         Status := No_Conv;
   end Bessel_J_Fill;

   procedure Bessel_Y_Fill
     (X : Real; Values : out Real_Array; Status : out R.Result)
   is
      Xf        : Long_Float;
      Y0, Y1, J : Long_Float;
   begin
      Values := [others => 0.0];
      if not Check_Fill (X, Values'Length, Status) then
         return;
      elsif not Open_Positive (X, Status) then
         return;
      end if;
      Xf := Long_Float (X);
      if Xf <= Series_Limit then
         Y01_Series (Xf, Y0, Y1);
      else
         Jy_Hankel (0, Xf, J, Y0);
         Jy_Hankel (1, Xf, J, Y1);
      end if;
      Recur_Fill (Xf, Values, Y0, Y1, 0.0, -1.0, 1.0, Status);
   exception
      when Failed =>
         Status := No_Conv;
   end Bessel_Y_Fill;

   procedure I_Fill
     (X      : Real;
      Values : out Real_Array;
      Scaled : Boolean;
      Status : out R.Result);
   procedure I_Fill
     (X      : Real;
      Values : out Real_Array;
      Scaled : Boolean;
      Status : out R.Result)
   is
      Xf : constant Long_Float := Long_Float (X);
      Ax : constant Long_Float := abs Xf;
   begin
      Values := [others => 0.0];
      if not Check_Fill (X, Values'Length, Status) then
         return;
      end if;
      if Ax <= Series_Limit then
         Fill_Series (Ax, Values, False, Exp (-Ax), Status);
      else
         Fill_Backward
           (Ax, Values, 0, 0, 1.0, I_Hankel (0, Ax), I_Hankel (1, Ax), Status);
      end if;
      if Status.Ok and then not Scaled then
         for I in Values'Range loop
            Put (Values, I, Exp_Up (Long_Float (Values (I)), Ax), Status);
            exit when not Status.Ok;
         end loop;
      end if;
      if Status.Ok and then Xf < 0.0 then
         Negate_Odd (Values);
      end if;
   exception
      when Failed =>
         Status := No_Conv;
   end I_Fill;

   procedure K_Fill
     (X      : Real;
      Values : out Real_Array;
      Scaled : Boolean;
      Status : out R.Result);
   procedure K_Fill
     (X      : Real;
      Values : out Real_Array;
      Scaled : Boolean;
      Status : out R.Result)
   is
      Xf   : Long_Float;
      Post : Long_Float;
      K0   : Long_Float;
      K1   : Long_Float := 0.0;
   begin
      Values := [others => 0.0];
      if not Check_Fill (X, Values'Length, Status) then
         return;
      elsif not Open_Positive (X, Status) then
         return;
      end if;
      Xf := Long_Float (X);
      Post := (if Scaled then 1.0 else Exp (-Xf));
      K0 := K_Scaled01 (False, Xf);
      if Values'Length > 1 then
         K1 := K_Scaled01 (True, Xf);
      end if;
      Recur_Fill (Xf, Values, K0, K1, 0.0, 1.0, Post, Status);
   end K_Fill;

   procedure Bessel_I_Fill
     (X : Real; Values : out Real_Array; Status : out R.Result) is
   begin
      I_Fill (X, Values, False, Status);
   end Bessel_I_Fill;

   procedure Bessel_Ie_Fill
     (X : Real; Values : out Real_Array; Status : out R.Result) is
   begin
      I_Fill (X, Values, True, Status);
   end Bessel_Ie_Fill;

   procedure Bessel_K_Fill
     (X : Real; Values : out Real_Array; Status : out R.Result) is
   begin
      K_Fill (X, Values, False, Status);
   end Bessel_K_Fill;

   procedure Bessel_Ke_Fill
     (X : Real; Values : out Real_Array; Status : out R.Result) is
   begin
      K_Fill (X, Values, True, Status);
   end Bessel_Ke_Fill;

   function Bessel_J0 (X : Real) return R.Result
   is (J_Eval (0, X));
   function Bessel_J1 (X : Real) return R.Result
   is (J_Eval (1, X));
   function Bessel_Y0 (X : Real) return R.Result
   is (Y_Eval (0, X));
   function Bessel_Y1 (X : Real) return R.Result
   is (Y_Eval (1, X));
   function Bessel_I0 (X : Real) return R.Result
   is (I_Eval (0, X, False));
   function Bessel_I1 (X : Real) return R.Result
   is (I_Eval (1, X, False));
   function Bessel_I0e (X : Real) return R.Result
   is (I_Eval (0, X, True));
   function Bessel_I1e (X : Real) return R.Result
   is (I_Eval (1, X, True));
   function Bessel_K0 (X : Real) return R.Result
   is (K_Eval (0, X, False));
   function Bessel_K1 (X : Real) return R.Result
   is (K_Eval (1, X, False));
   function Bessel_K0e (X : Real) return R.Result
   is (K_Eval (0, X, True));
   function Bessel_K1e (X : Real) return R.Result
   is (K_Eval (1, X, True));

   package Exf is new Ricemath_Special.Extended (Real);
   use Interfaces.C;
   use Ricemath_Special.Uncertain_C;
   function C64_Jn
     (N : int; X : double; V : out double; D : out C_Detail) return int
   with Import, Convention => C, External_Name => "rm_special_bessel_jn";
   function C32_Jn
     (N : int; X : C_float; V : out C_float; D : out C_Detail) return int
   with
     Import,
     Convention    => C,
     External_Name => "rm_special_bessel_jn" & "_f32";
   function C64_Yn
     (N : int; X : double; V : out double; D : out C_Detail) return int
   with Import, Convention => C, External_Name => "rm_special_bessel_yn";
   function C32_Yn
     (N : int; X : C_float; V : out C_float; D : out C_Detail) return int
   with
     Import,
     Convention    => C,
     External_Name => "rm_special_bessel_yn" & "_f32";
   function C64_In
     (N : int; X : double; V : out double; D : out C_Detail) return int
   with Import, Convention => C, External_Name => "rm_special_bessel_in";
   function C32_In
     (N : int; X : C_float; V : out C_float; D : out C_Detail) return int
   with
     Import,
     Convention    => C,
     External_Name => "rm_special_bessel_in" & "_f32";
   function C64_Ine
     (N : int; X : double; V : out double; D : out C_Detail) return int
   with Import, Convention => C, External_Name => "rm_special_bessel_ine";
   function C32_Ine
     (N : int; X : C_float; V : out C_float; D : out C_Detail) return int
   with
     Import,
     Convention    => C,
     External_Name => "rm_special_bessel_ine" & "_f32";
   function C64_Kn
     (N : int; X : double; V : out double; D : out C_Detail) return int
   with Import, Convention => C, External_Name => "rm_special_bessel_kn";
   function C32_Kn
     (N : int; X : C_float; V : out C_float; D : out C_Detail) return int
   with
     Import,
     Convention    => C,
     External_Name => "rm_special_bessel_kn" & "_f32";
   function C64_Kne
     (N : int; X : double; V : out double; D : out C_Detail) return int
   with Import, Convention => C, External_Name => "rm_special_bessel_kne";
   function C32_Kne
     (N : int; X : C_float; V : out C_float; D : out C_Detail) return int
   with
     Import,
     Convention    => C,
     External_Name => "rm_special_bessel_kne" & "_f32";
   generic
      with
        function C64
          (N : int; X : double; V : out double; D : out C_Detail) return int;
      with
        function C32
          (N : int; X : C_float; V : out C_float; D : out C_Detail) return int;
   function Integer_Order (N : Integer; X : Real) return R.Result;
   function Integer_Order (N : Integer; X : Real) return R.Result is
      V    : double := 0.0;
      Vf   : C_float := 0.0;
      D    : C_Detail;
      Code : int;
   begin
      if N < -Max_Order or else N > Max_Order then
         return Order_Too_Large;
      end if;
      if Real'Digits <= Float'Digits then
         Code := C32 (int (N), C_float (X), Vf, D);
         V := double (Vf);
      else
         Code := C64 (int (N), double (X), V, D);
      end if;
      if Code /= 0 then
         return R.Fail (Exf.Failure (Integer (Code), D));
      end if;
      return R.Success (Real (V));
   end Integer_Order;
   function Jn_Impl is new Integer_Order (C64_Jn, C32_Jn);
   function Bessel_Jn (N : Integer; X : Real) return R.Result
   is (Jn_Impl (N, X));
   function Yn_Impl is new Integer_Order (C64_Yn, C32_Yn);
   function Bessel_Yn (N : Integer; X : Real) return R.Result
   is (Yn_Impl (N, X));
   function In_Impl is new Integer_Order (C64_In, C32_In);
   function Bessel_In (N : Integer; X : Real) return R.Result
   is (In_Impl (N, X));
   function Ine_Impl is new Integer_Order (C64_Ine, C32_Ine);
   function Bessel_Ine (N : Integer; X : Real) return R.Result
   is (Ine_Impl (N, X));
   function Kn_Impl is new Integer_Order (C64_Kn, C32_Kn);
   function Bessel_Kn (N : Integer; X : Real) return R.Result
   is (Kn_Impl (N, X));
   function Kne_Impl is new Integer_Order (C64_Kne, C32_Kne);
   function Bessel_Kne (N : Integer; X : Real) return R.Result
   is (Kne_Impl (N, X));
end Ricemath_Special.Bessel;
