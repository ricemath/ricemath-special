with Ada.Numerics.Long_Elementary_Functions;

package body Ricemath_Special.Airy
  with SPARK_Mode => Off
is
   --  Float arithmetic is done in Long_Float, as the Rust module does.
   use Ada.Numerics.Long_Elementary_Functions;

   Pi        : constant Long_Float := Ada.Numerics.Pi;
   Switch    : constant Long_Float := 9.0;
   Max_Zeros : constant := 100_000;

   type Dd is record
      Hi, Lo : Long_Float;
   end record;

   Ai0     : constant Dd :=
     (0.355_028_053_887_817_2, 2.052_336_324_362_12e-17);
   Aip0neg : constant Dd :=
     (0.258_819_403_792_806_8, -2.522_243_111_610_832e-17);
   Pi_Low  : constant Long_Float := 1.224_646_799_147_353_2e-16;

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

   type Dd4 is array (0 .. 3) of Dd;
   type F4 is array (0 .. 3) of Long_Float;

   type Quad_F is record
      Ai, Aip, Bi, Bip : Long_Float;
   end record;

   function Series (X : Long_Float) return Dd4;
   function Series (X : Long_Float) return Dd4 is
      X2    : constant Dd := Two_Prod (X, X);
      X3    : constant Dd := Mul (X2, (X, 0.0));
      First : constant Dd := Div (X2, 2.0);
      Term  : Dd4 := [(1.0, 0.0), (X, 0.0), First, (1.0, 0.0)];
      Sum   : Dd4 := Term;
      Big   : F4 := [1.0, abs X, abs First.Hi, 1.0];
      Divs  : F4;
      Kf    : Long_Float;
      Done  : Boolean;
   begin
      for K in 1 .. 399 loop
         Kf := Long_Float (K);
         Divs :=
           [(3.0 * Kf - 1.0) * (3.0 * Kf),
            (3.0 * Kf) * (3.0 * Kf + 1.0),
            (if K > 1 then 3.0 * (Kf - 1.0) * (3.0 * Kf - 1.0) else 0.0),
            (3.0 * Kf - 2.0) * (3.0 * Kf)];
         Done := K > 2;
         for I in 0 .. 3 loop
            if Divs (I) /= 0.0 then
               Term (I) := Div (Mul (Term (I), X3), Divs (I));
               Sum (I) := Add (Sum (I), Term (I));
               Big (I) := Long_Float'Max (Big (I), abs Term (I).Hi);
               Done := Done and then abs Term (I).Hi <= 1.0e-34 * Big (I);
            end if;
         end loop;
         exit when Done and then 3.0 * Kf > abs X * 1.5;
      end loop;
      return Sum;
   end Series;

   function Small (X : Long_Float) return Quad_F;
   function Small (X : Long_Float) return Quad_F is
      S  : constant Dd4 := Series (X);
      S3 : constant Long_Float := Sqrt (3.0);
   begin
      return
        (Ai  => Val (Add (Mul (Ai0, S (0)), Neg (Mul (Aip0neg, S (1))))),
         Aip => Val (Add (Mul (Ai0, S (2)), Neg (Mul (Aip0neg, S (3))))),
         Bi  => S3 * Val (Add (Mul (Ai0, S (0)), Mul (Aip0neg, S (1)))),
         Bip => S3 * Val (Add (Mul (Ai0, S (2)), Mul (Aip0neg, S (3)))));
   end Small;

   function Zeta_Dd (Z : Long_Float) return Dd;
   function Zeta_Dd (Z : Long_Float) return Dd is
      S  : constant Long_Float := Sqrt (Z);
      P  : Dd;
      Lo : Long_Float;
      Zs : Dd;
   begin
      if Z > 1.0e30 or else Z = 0.0 then
         return (2.0 * Z * S / 3.0, 0.0);
      end if;
      P := Two_Prod (S, S);
      Lo := ((Z - P.Hi) - P.Lo) / (2.0 * S);
      Zs := Mul ((Z, 0.0), (S, Lo));
      return Div ((2.0 * Zs.Hi, 2.0 * Zs.Lo), 3.0);
   end Zeta_Dd;

   type Asym is record
      Alt_U, Alt_V, Pos_U, Pos_V, Pu, Qu, Pv, Qv : Long_Float;
   end record;

   function Asymptotic (Zeta : Long_Float) return Asym;
   function Asymptotic (Zeta : Long_Float) return Asym is
      A                   : Asym := (1.0, 1.0, 1.0, 1.0, 1.0, 0.0, 1.0, 0.0);
      T                   : Long_Float := 1.0;
      Next, Tv, S, Sg, Kf : Long_Float;
   begin
      for K in 1 .. 199 loop
         Kf := Long_Float (K);
         Next :=
           T
           * (6.0 * Kf - 5.0)
           * (6.0 * Kf - 3.0)
           * (6.0 * Kf - 1.0)
           / (216.0 * Kf * (2.0 * Kf - 1.0) * Zeta);
         exit when Next > T;
         T := Next;
         Tv := -(6.0 * Kf + 1.0) / (6.0 * Kf - 1.0) * T;
         S := (if K mod 2 = 0 then 1.0 else -1.0);
         A.Alt_U := A.Alt_U + S * T;
         A.Alt_V := A.Alt_V + S * Tv;
         A.Pos_U := A.Pos_U + T;
         A.Pos_V := A.Pos_V + Tv;
         Sg := (if (K / 2) mod 2 = 0 then 1.0 else -1.0);
         if K mod 2 = 0 then
            A.Pu := A.Pu + Sg * T;
            A.Pv := A.Pv + Sg * Tv;
         else
            A.Qu := A.Qu + Sg * T;
            A.Qv := A.Qv + Sg * Tv;
         end if;
         exit when T <= 1.0e-20 * abs A.Pos_U;
      end loop;
      return A;
   end Asymptotic;

   function Half_Exp (Zeta : Dd; Sign : Long_Float) return Long_Float
   is (Exp (Sign * 0.5 * Zeta.Hi) * (1.0 + Sign * 0.5 * Zeta.Lo));

   function Quad_Eval (X : Long_Float; Scaled : Boolean) return Quad_F;
   function Quad_Eval (X : Long_Float; Scaled : Boolean) return Quad_F is
      Q      : Quad_F;
      Z      : Long_Float;
      Zd     : Dd;
      Hm, Hp : Long_Float;
   begin
      if abs X <= Switch then
         Q := Small (X);
         if Scaled then
            Zd := Zeta_Dd (X);
            Hm := Half_Exp (Zd, -1.0);
            Hp := Half_Exp (Zd, 1.0);
            Q.Ai := Q.Ai * Hp * Hp;
            Q.Aip := Q.Aip * Hp * Hp;
            Q.Bi := Q.Bi * Hm * Hm;
            Q.Bip := Q.Bip * Hm * Hm;
         end if;
         return Q;
      end if;
      Z := abs X;
      Zd := Zeta_Dd (Z);
      declare
         A       : constant Asym := Asymptotic (Zd.Hi);
         Q4      : constant Long_Float := Sqrt (Sqrt (Z));
         Sqrt_Pi : constant Long_Float := Sqrt (Pi);
         Pref    : constant Long_Float := 1.0 / (Sqrt_Pi * Q4);
         Dpref   : constant Long_Float := Q4 / Sqrt_Pi;
         Th      : constant Dd := Two_Sum (Zd.Hi, -(Pi / 4.0));
         Lo      : constant Long_Float := Th.Lo + Zd.Lo - 0.25 * Pi_Low;
         S0      : constant Long_Float := Sin (Th.Hi);
         C0      : constant Long_Float := Cos (Th.Hi);
         H       : constant Long_Float := 0.5 * Lo * Lo;
         S       : constant Long_Float := S0 + Lo * C0 - H * S0;
         C       : constant Long_Float := C0 - Lo * S0 - H * C0;
      begin
         if X > 0.0 then
            Q :=
              (Ai  => 0.5 * Pref * A.Alt_U,
               Aip => -0.5 * Dpref * A.Alt_V,
               Bi  => Pref * A.Pos_U,
               Bip => Dpref * A.Pos_V);
            if not Scaled then
               Hm := Half_Exp (Zd, -1.0);
               Hp := Half_Exp (Zd, 1.0);
               Q.Ai := Q.Ai * Hm * Hm;
               Q.Aip := Q.Aip * Hm * Hm;
               Q.Bi := Q.Bi * Hp * Hp;
               Q.Bip := Q.Bip * Hp * Hp;
            end if;
            return Q;
         end if;
         return
           (Ai  => Pref * (C * A.Pu + S * A.Qu),
            Aip => Dpref * (S * A.Pv - C * A.Qv),
            Bi  => Pref * (-S * A.Pu + C * A.Qu),
            Bip => Dpref * (C * A.Pv + S * A.Qv));
      end;
   end Quad_Eval;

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

   function Check
     (X : Real; Scaled : Boolean; Fail : out R.Result) return Boolean;
   function Check
     (X : Real; Scaled : Boolean; Fail : out R.Result) return Boolean is
   begin
      Fail := R.Success (0.0);
      if not (abs X <= Real'Last) then
         Fail := R.Fail (Invalid_Input_Error ("x", "must be finite"));
         return False;
      elsif Scaled and then X < 0.0 then
         Fail :=
           R.Fail (Invalid_Input_Error ("x", "must be finite and at least 0"));
         return False;
      end if;
      return True;
   end Check;

   type Which is (W_Ai, W_Aip, W_Bi, W_Bip);

   function One (X : Real; W : Which; Scaled : Boolean) return R.Result;
   function One (X : Real; W : Which; Scaled : Boolean) return R.Result is
      Fail : R.Result;
      Q    : Quad_F;
   begin
      if not Check (X, Scaled, Fail) then
         return Fail;
      end if;
      Q := Quad_Eval (Long_Float (X), Scaled);
      case W is
         when W_Ai  =>
            return Finish (Q.Ai);

         when W_Aip =>
            return Finish (Q.Aip);

         when W_Bi  =>
            return Finish (Q.Bi);

         when W_Bip =>
            return Finish (Q.Bip);
      end case;
   end One;

   function Airy_Ai (X : Real) return R.Result
   is (One (X, W_Ai, False));
   function Airy_Aip (X : Real) return R.Result
   is (One (X, W_Aip, False));
   function Airy_Bi (X : Real) return R.Result
   is (One (X, W_Bi, False));
   function Airy_Bip (X : Real) return R.Result
   is (One (X, W_Bip, False));
   function Airy_Aie (X : Real) return R.Result
   is (One (X, W_Ai, True));
   function Airy_Aipe (X : Real) return R.Result
   is (One (X, W_Aip, True));
   function Airy_Bie (X : Real) return R.Result
   is (One (X, W_Bi, True));
   function Airy_Bipe (X : Real) return R.Result
   is (One (X, W_Bip, True));

   procedure All_Four
     (X : Real; Scaled : Boolean; Values : out Quad; Status : out R.Result);
   procedure All_Four
     (X : Real; Scaled : Boolean; Values : out Quad; Status : out R.Result)
   is
      Q          : Quad_F;
      A, B, C, D : R.Result;
   begin
      Values := (others => 0.0);
      if not Check (X, Scaled, Status) then
         return;
      end if;
      Q := Quad_Eval (Long_Float (X), Scaled);
      A := Finish (Q.Ai);
      B := Finish (Q.Aip);
      C := Finish (Q.Bi);
      D := Finish (Q.Bip);
      if not A.Ok then
         Status := A;
      elsif not B.Ok then
         Status := B;
      elsif not C.Ok then
         Status := C;
      elsif not D.Ok then
         Status := D;
      else
         Values := (A.Value, B.Value, C.Value, D.Value);
      end if;
   end All_Four;

   procedure Airy (X : Real; Values : out Quad; Status : out R.Result) is
   begin
      All_Four (X, False, Values, Status);
   end Airy;

   procedure Airy_Scaled (X : Real; Values : out Quad; Status : out R.Result)
   is
   begin
      All_Four (X, True, Values, Status);
   end Airy_Scaled;

   function Zero
     (W : Which; K : Natural; Fail : out R.Result) return Long_Float;
   function Zero
     (W : Which; K : Natural; Fail : out R.Result) return Long_Float
   is
      Kf      : constant Long_Float := Long_Float (K) + 1.0;
      Quarter : constant Long_Float :=
        (case W is
           when W_Ai | W_Bip => 4.0 * Kf - 1.0,
           when W_Aip | W_Bi => 4.0 * Kf - 3.0);
      Zeta    : constant Long_Float := Quarter * (Pi / 4.0);
      X       : Long_Float := -((1.5 * Zeta)**(2.0 / 3.0));
      Q       : Quad_F;
      Dx      : Long_Float;
   begin
      Fail := R.Success (0.0);
      for Iter in 1 .. 60 loop
         Q := Quad_Eval (X, False);
         Dx :=
           (case W is
              when W_Ai  => Q.Ai / Q.Aip,
              when W_Aip => Q.Aip / (X * Q.Ai),
              when W_Bi  => Q.Bi / Q.Bip,
              when W_Bip => Q.Bip / (X * Q.Bi));
         X := X - Dx;
         if abs Dx <= 2.0 * Long_Float'Model_Epsilon * abs X then
            return X;
         end if;
      end loop;
      Fail :=
        R.Fail
          (No_Convergence_Error
             ("Newton's method for a zero did not converge"));
      return X;
   end Zero;

   procedure Zeros (W : Which; Values : out Real_Array; Status : out R.Result);
   procedure Zeros (W : Which; Values : out Real_Array; Status : out R.Result)
   is
      V : Long_Float;
      F : R.Result;
   begin
      Values := [others => 0.0];
      Status := R.Success (0.0);
      if Values'Length > Max_Zeros then
         Status :=
           R.Fail
             (Invalid_Input_Error ("out", "the slice is longer than 100000"));
         return;
      end if;
      for I in Values'Range loop
         V := Zero (W, I - Values'First, F);
         if not F.Ok then
            Status := F;
            return;
         end if;
         F := Finish (V);
         if not F.Ok then
            Status := F;
            return;
         end if;
         Values (I) := F.Value;
      end loop;
   end Zeros;

   procedure Airy_Ai_Zeros (Values : out Real_Array; Status : out R.Result) is
   begin
      Zeros (W_Ai, Values, Status);
   end Airy_Ai_Zeros;

   procedure Airy_Aip_Zeros (Values : out Real_Array; Status : out R.Result) is
   begin
      Zeros (W_Aip, Values, Status);
   end Airy_Aip_Zeros;

   procedure Airy_Bi_Zeros (Values : out Real_Array; Status : out R.Result) is
   begin
      Zeros (W_Bi, Values, Status);
   end Airy_Bi_Zeros;

   procedure Airy_Bip_Zeros (Values : out Real_Array; Status : out R.Result) is
   begin
      Zeros (W_Bip, Values, Status);
   end Airy_Bip_Zeros;

end Ricemath_Special.Airy;
