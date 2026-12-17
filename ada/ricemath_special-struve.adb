with Ada.Numerics.Long_Elementary_Functions;

package body Ricemath_Special.Struve
  with SPARK_Mode => Off
is
   --  Float arithmetic is done in Long_Float, as the Rust module does.

   use Ada.Numerics.Long_Elementary_Functions;

   Pi : constant Long_Float := Ada.Numerics.Pi;

   type Dd is record
      Hi, Lo : Long_Float;
   end record;

   --  Double-double arithmetic, as in src/struve.rs.
   function Quick (A, B : Long_Float) return Dd
   is (A + B, B - ((A + B) - A));

   function Two_Sum (A, B : Long_Float) return Dd
   is (declare
         S : constant Long_Float := A + B;
         V : constant Long_Float := S - A;
       begin
         (S, (A - (S - V)) + (B - V)));

   function Hi_Part (X : Long_Float) return Long_Float
   is (134_217_729.0 * X - (134_217_729.0 * X - X));

   function Two_Prod (A, B : Long_Float) return Dd
   is (declare
         P  : constant Long_Float := A * B;
         Ah : constant Long_Float := Hi_Part (A);
         Bh : constant Long_Float := Hi_Part (B);
         Al : constant Long_Float := A - Ah;
         Bl : constant Long_Float := B - Bh;
       begin
         (P, ((Ah * Bh - P) + Ah * Bl + Al * Bh) + Al * Bl));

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

   function Series
     (X : Long_Float; Order : Natural; Alt : Boolean) return Long_Float;
   --  Sum with ratio -+x^2 / ((2j+3)(2j+3+2 order)); Alt selects the sign.
   function Series
     (X : Long_Float; Order : Natural; Alt : Boolean) return Long_Float
   is
      X2        : constant Dd := Two_Prod (X, X);
      Term, Sum : Dd := (1.0, 0.0);
      J         : Long_Float := 0.0;
   begin
      for Unused in 1 .. 4000 loop
         Term :=
           Div
             (Mul (Term, X2),
              (2.0 * J + 3.0) * (2.0 * J + 3.0 + 2.0 * Long_Float (Order)));
         if Alt then
            Term := (-Term.Hi, -Term.Lo);
         end if;
         Sum := Add (Sum, Term);
         exit when J > X and then abs Term.Hi <= 1.0e-34 * abs Sum.Hi;
         J := J + 1.0;
      end loop;
      return Sum.Hi + Sum.Lo;
   end Series;

   function H_Large (X : Long_Float; Order : Natural) return Long_Float;
   --  H_order(x) for x > 36 and Order 0 or 1.
   function H_Large (X : Long_Float; Order : Natural) return Long_Float is
      Mu       : constant Long_Float := 4.0 * Long_Float (Order * Order);
      Inv      : constant Long_Float := 2.0 / X;
      P, A, Xk : Long_Float := 1.0;
      G        : Long_Float := 1.0;
      Q, Rs    : Long_Float := 0.0;
      H        : Long_Float := -2.0;
      Pw       : Long_Float := (if Order = 0 then Inv else 1.0);
      Last     : Long_Float := Long_Float'Last;
      T        : Long_Float;
   begin
      for K in 1 .. 79 loop
         A := A * ((Mu - Long_Float (2 * K - 1)**2) / (Long_Float (K) * 8.0));
         Xk := Xk * X;
         T := A / Xk;
         exit when abs T > Last;
         Last := abs T;
         T := (if K mod 4 >= 2 then -T else T);
         if K mod 2 = 0 then
            P := P + T;
         else
            Q := Q + T;
         end if;
         exit when Last < 1.0e-18;
      end loop;
      Last := Long_Float'Last;
      for K in 0 .. 79 loop
         T := (if Order = 0 then G * G * Pw else -G * H * Pw);
         T := (if K mod 2 = 1 then -T else T);
         exit when abs T > Last;
         Last := abs T;
         Rs := Rs + T;
         exit when Last < 1.0e-18 * abs Rs;
         H := H * (Long_Float (K) - 0.5);
         G := G * (Long_Float (K) + 0.5);
         Pw := Pw * (Inv * Inv);
      end loop;
      T := X - Long_Float (Order) * (Pi / 2.0) - Pi / 4.0;
      return Sqrt (2.0 / (Pi * X)) * (P * Sin (T) + Q * Cos (T)) + Rs / Pi;
   end H_Large;

   function Eval
     (X : Real; Order : Natural; Modified : Boolean) return R.Result;
   --  H or L of order 0 or 1; L overflows the Long_Float series above 720.
   function Eval
     (X : Real; Order : Natural; Modified : Boolean) return R.Result
   is
      Overflow : constant String :=
        "the result is not a finite value of the type";
      Ax       : Long_Float;
      V        : Long_Float;
   begin
      if not (abs X <= Real'Last) then
         return R.Fail (Invalid_Input_Error ("x", "must be finite"));
      end if;
      Ax := abs Long_Float (X);
      if Modified and then Ax > 720.0 then
         return R.Fail (No_Value_Error (Overflow));
      end if;
      V :=
        (if not Modified and then Ax > 36.0
         then H_Large (Ax, Order)
         elsif Order = 0
         then 2.0 * Ax / Pi * Series (Ax, 0, not Modified)
         else 2.0 * Ax * Ax / (3.0 * Pi) * Series (Ax, 1, not Modified));
      if not (abs V <= Long_Float (Real'Last)) then
         return R.Fail (No_Value_Error (Overflow));
      end if;
      return R.Success (Real (if Order = 0 and then X < 0.0 then -V else V));
   end Eval;

   function Struve_H0 (X : Real) return R.Result
   is (Eval (X, 0, False));
   function Struve_H1 (X : Real) return R.Result
   is (Eval (X, 1, False));
   function Struve_L0 (X : Real) return R.Result
   is (Eval (X, 0, True));
   function Struve_L1 (X : Real) return R.Result
   is (Eval (X, 1, True));

end Ricemath_Special.Struve;
