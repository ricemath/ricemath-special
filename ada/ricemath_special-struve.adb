with Ada.Numerics.Long_Elementary_Functions;

package body Ricemath_Special.Struve
  with SPARK_Mode => Off
is
   --  Float arithmetic is done in Long_Float, as the Rust module does.

   package Math renames Ada.Numerics.Long_Elementary_Functions;

   Pi      : constant Long_Float := Ada.Numerics.Pi;
   Half_Pi : constant Long_Float := Pi / 2.0;
   Quarter : constant Long_Float := Pi / 4.0;

   Series_Limit : constant Long_Float := 36.0;
   L_Limit      : constant Long_Float := 720.0;

   type Dd is record
      Hi, Lo : Long_Float;
   end record;

   function Quick (A, B : Long_Float) return Dd;
   function Quick (A, B : Long_Float) return Dd is
      S : constant Long_Float := A + B;
   begin
      return (S, B - (S - A));
   end Quick;

   function Two_Sum (A, B : Long_Float) return Dd;
   function Two_Sum (A, B : Long_Float) return Dd is
      S : constant Long_Float := A + B;
      V : constant Long_Float := S - A;
   begin
      return (S, (A - (S - V)) + (B - V));
   end Two_Sum;

   function Two_Prod (A, B : Long_Float) return Dd;
   function Two_Prod (A, B : Long_Float) return Dd is
      function Hi_Part (X : Long_Float) return Long_Float;
      function Hi_Part (X : Long_Float) return Long_Float is
         C : constant Long_Float := 134_217_729.0 * X;
      begin
         return C - (C - X);
      end Hi_Part;
      P  : constant Long_Float := A * B;
      Ah : constant Long_Float := Hi_Part (A);
      Al : constant Long_Float := A - Ah;
      Bh : constant Long_Float := Hi_Part (B);
      Bl : constant Long_Float := B - Bh;
   begin
      return (P, ((Ah * Bh - P) + Ah * Bl + Al * Bh) + Al * Bl);
   end Two_Prod;

   function Add (A, B : Dd) return Dd;
   function Add (A, B : Dd) return Dd is
      S : constant Dd := Two_Sum (A.Hi, B.Hi);
      T : constant Dd := Two_Sum (A.Lo, B.Lo);
      U : constant Dd := Quick (S.Hi, S.Lo + T.Hi);
   begin
      return Quick (U.Hi, U.Lo + T.Lo);
   end Add;

   function Mul (A, B : Dd) return Dd;
   function Mul (A, B : Dd) return Dd is
      P : constant Dd := Two_Prod (A.Hi, B.Hi);
   begin
      return Quick (P.Hi, P.Lo + (A.Hi * B.Lo + A.Lo * B.Hi));
   end Mul;

   function Div (A : Dd; D : Long_Float) return Dd;
   function Div (A : Dd; D : Long_Float) return Dd is
      Q1 : constant Long_Float := A.Hi / D;
      P  : constant Dd := Two_Prod (Q1, D);
   begin
      return Quick (Q1, (((A.Hi - P.Hi) - P.Lo) + A.Lo) / D);
   end Div;

   function Series
     (X : Long_Float; Order : Natural; Alt : Boolean) return Long_Float;
   --  Sum with ratio -+x^2 / ((2j+3)(2j+3+2 order)); Alt selects the sign.
   function Series
     (X : Long_Float; Order : Natural; Alt : Boolean) return Long_Float
   is
      X2   : constant Dd := Two_Prod (X, X);
      Term : Dd := (1.0, 0.0);
      Sum  : Dd := Term;
      J    : Long_Float := 0.0;
   begin
      for Unused in 1 .. 4000 loop
         declare
            D : constant Long_Float :=
              (2.0 * J + 3.0) * (2.0 * J + 3.0 + 2.0 * Long_Float (Order));
         begin
            Term := Div (Mul (Term, X2), D);
            if Alt then
               Term := (-Term.Hi, -Term.Lo);
            end if;
            Sum := Add (Sum, Term);
            exit when J > X and then abs Term.Hi <= 1.0e-34 * abs Sum.Hi;
            J := J + 1.0;
         end;
      end loop;
      return Sum.Hi + Sum.Lo;
   end Series;

   function H_Large (X : Long_Float; Order : Natural) return Long_Float;
   --  H_order(x) for x > 36 and Order 0 or 1.
   function H_Large (X : Long_Float; Order : Natural) return Long_Float is
      Mu   : constant Long_Float := 4.0 * Long_Float (Order * Order);
      P    : Long_Float := 1.0;
      Q    : Long_Float := 0.0;
      A    : Long_Float := 1.0;
      Last : Long_Float := Long_Float'Last;
      Xk   : Long_Float := 1.0;
      Inv  : constant Long_Float := 2.0 / X;
      G    : Long_Float := 1.0;
      H    : Long_Float := -2.0;
      Pw   : Long_Float := (if Order = 0 then Inv else 1.0);
      Rs   : Long_Float := 0.0;
      Prev : Long_Float := Long_Float'Last;
   begin
      for K in 1 .. 79 loop
         declare
            Odd : constant Long_Float := Long_Float (2 * K - 1);
            T   : Long_Float;
         begin
            A := A * ((Mu - Odd * Odd) / (Long_Float (K) * 8.0));
            Xk := Xk * X;
            T := A / Xk;
            exit when abs T > Last;
            Last := abs T;
            case K mod 4 is
               when 0      =>
                  P := P + T;

               when 1      =>
                  Q := Q + T;

               when 2      =>
                  P := P - T;

               when others =>
                  Q := Q - T;
            end case;
            exit when Last < 1.0e-18;
         end;
      end loop;
      declare
         Chi : constant Long_Float :=
           X - Long_Float (Order) * Half_Pi - Quarter;
         Y   : constant Long_Float :=
           Math.Sqrt (2.0 / (Pi * X))
           * (P * Math.Sin (Chi) + Q * Math.Cos (Chi));
      begin
         for K in 0 .. 79 loop
            declare
               T : Long_Float :=
                 (if Order = 0 then G * G * Pw else -G * H * Pw);
            begin
               if K mod 2 = 1 then
                  T := -T;
               end if;
               exit when abs T > Prev;
               Prev := abs T;
               Rs := Rs + T;
               exit when Prev < 1.0e-18 * abs Rs;
               H := H * (Long_Float (K) - 0.5);
               G := G * (Long_Float (K) + 0.5);
               Pw := Pw * (Inv * Inv);
            end;
         end loop;
         return Y + Rs / Pi;
      end;
   end H_Large;

   function Finite (X : Real) return Boolean;
   function Finite (X : Real) return Boolean is
   begin
      return abs X <= Real'Last;
   end Finite;

   function Overflow return R.Result;
   function Overflow return R.Result is
   begin
      return
        R.Fail
          (No_Value_Error ("the result is not a finite value of the type"));
   end Overflow;

   function Finish (V : Long_Float; Negate : Boolean) return R.Result;
   --  Round to the type; No_Value when the result is not finite there.
   function Finish (V : Long_Float; Negate : Boolean) return R.Result is
      W : constant Long_Float := (if Negate then -V else V);
   begin
      if not (abs W <= Long_Float (Real'Last)) then
         return Overflow;
      end if;
      return R.Success (Real (W));
   end Finish;

   function H (X : Real; Order : Natural) return R.Result;
   function H (X : Real; Order : Natural) return R.Result is
   begin
      if not Finite (X) then
         return R.Fail (Invalid_Input_Error ("x", "must be finite"));
      end if;
      declare
         Xd : constant Long_Float := Long_Float (X);
         Ax : constant Long_Float := abs Xd;
         V  : constant Long_Float :=
           (if Ax > Series_Limit
            then H_Large (Ax, Order)
            elsif Order = 0
            then 2.0 * Ax / Pi * Series (Ax, 0, True)
            else 2.0 * Ax * Ax / (3.0 * Pi) * Series (Ax, 1, True));
      begin
         return Finish (V, Order = 0 and then Xd < 0.0);
      end;
   end H;

   function L (X : Real; Order : Natural) return R.Result;
   function L (X : Real; Order : Natural) return R.Result is
   begin
      if not Finite (X) then
         return R.Fail (Invalid_Input_Error ("x", "must be finite"));
      end if;
      declare
         Xd : constant Long_Float := Long_Float (X);
         Ax : constant Long_Float := abs Xd;
      begin
         if Ax > L_Limit then
            return Overflow;
         end if;
         return
           Finish
             ((if Order = 0
               then 2.0 * Ax / Pi * Series (Ax, 0, False)
               else 2.0 * Ax * Ax / (3.0 * Pi) * Series (Ax, 1, False)),
              Order = 0 and then Xd < 0.0);
      end;
   end L;

   function Struve_H0 (X : Real) return R.Result
   is (H (X, 0));
   function Struve_H1 (X : Real) return R.Result
   is (H (X, 1));
   function Struve_L0 (X : Real) return R.Result
   is (L (X, 0));
   function Struve_L1 (X : Real) return R.Result
   is (L (X, 1));

end Ricemath_Special.Struve;
