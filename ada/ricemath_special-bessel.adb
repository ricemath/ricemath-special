with Ada.Numerics.Long_Elementary_Functions;

package body Ricemath_Special.Bessel
  with SPARK_Mode => Off
is
   --  Float arithmetic is done in Long_Float, as the Rust module does.
   use Ada.Numerics.Long_Elementary_Functions;

   Pi          : constant Long_Float := Ada.Numerics.Pi;
   Euler_Gamma : constant Long_Float := 0.577_215_664_901_532_9;
   Series_Limit : constant Long_Float := 25.0;
   Failed      : exception;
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

   function Neg (A : Dd) return Dd is ((-A.Hi, -A.Lo));
   function Val (A : Dd) return Long_Float is (A.Hi + A.Lo);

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
            when 1 => Q := Q + T;
            when 2 => P := P - T;
            when 3 => Q := Q - T;
            when others => P := P + T;
         end case;
         A := A + (if K mod 2 = 0 then T else -T);
         exit when abs T < 1.0e-18;
      end loop;
   end Hankel_Sums;

   procedure Jy_Hankel (N : Natural; X : Long_Float; J, Y : out Long_Float);
   procedure Jy_Hankel (N : Natural; X : Long_Float; J, Y : out Long_Float) is
      P, Q, A : Long_Float;
      C       : constant Long_Float := Cos (X);
      S       : constant Long_Float := Sin (X);
      R       : constant Long_Float := Sqrt (0.5);
      Cp, Sp  : Long_Float;
      Cos_Chi, Sin_Chi, F : Long_Float;
   begin
      Hankel_Sums (N, X, P, Q, A);
      case N mod 4 is
         when 0 => Cp := 1.0; Sp := 1.0;
         when 1 => Cp := -1.0; Sp := 1.0;
         when 2 => Cp := -1.0; Sp := -1.0;
         when others => Cp := 1.0; Sp := -1.0;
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
      H    : constant Long_Float := Long_Float'Min (0.5 / Sqrt (X), 0.25);
      Sum  : Long_Float := 0.5;
      Prev : Long_Float := Long_Float'Last;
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

   function Bad_X (X : Real) return Boolean is (not (abs X <= Real'Last));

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
      when Failed => return No_Conv;
   end J_Eval;

   function Open_Positive (X : Real; Fail : out R.Result) return Boolean;
   function Open_Positive (X : Real; Fail : out R.Result) return Boolean is
   begin
      if not (abs X <= Real'Last) or else X < 0.0 then
         Fail :=
           R.Fail
             (Invalid_Input_Error ("x", "must be finite and at least 0"));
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
      when Failed => return No_Conv;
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
      when Failed => return No_Conv;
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

   function Bessel_J0 (X : Real) return R.Result is (J_Eval (0, X));
   function Bessel_J1 (X : Real) return R.Result is (J_Eval (1, X));
   function Bessel_Y0 (X : Real) return R.Result is (Y_Eval (0, X));
   function Bessel_Y1 (X : Real) return R.Result is (Y_Eval (1, X));
   function Bessel_I0 (X : Real) return R.Result is (I_Eval (0, X, False));
   function Bessel_I1 (X : Real) return R.Result is (I_Eval (1, X, False));
   function Bessel_I0e (X : Real) return R.Result is (I_Eval (0, X, True));
   function Bessel_I1e (X : Real) return R.Result is (I_Eval (1, X, True));
   function Bessel_K0 (X : Real) return R.Result is (K_Eval (0, X, False));
   function Bessel_K1 (X : Real) return R.Result is (K_Eval (1, X, False));
   function Bessel_K0e (X : Real) return R.Result is (K_Eval (0, X, True));
   function Bessel_K1e (X : Real) return R.Result is (K_Eval (1, X, True));

end Ricemath_Special.Bessel;
