with Ada.Numerics.Long_Elementary_Functions;
with Ricemath_Special.Fresnel_Trig_Consts;
with Ricemath_Special.Gamma;
with Ricemath_Special.Incomplete_Gamma;

package body Ricemath_Special.Fresnel_Trig
  with SPARK_Mode => Off
is
   --  A port of the Rust modules fresnel and trig_integrals: the same
   --  series, the same Chebyshev tables and the same change points. The
   --  work is done in Long_Float and the result is rounded to Real.
   use Ada.Numerics.Long_Elementary_Functions;
   use Ricemath_Special.Fresnel_Trig_Consts;

   package G64 is new Ricemath_Special.Gamma (Long_Float);
   package Ig64 is new Ricemath_Special.Incomplete_Gamma (G64);

   Pi          : constant Long_Float := Ada.Numerics.Pi;
   Euler_Gamma : constant Long_Float := 0.577_215_664_901_532_9;

   Fresnel_Series_Limit : constant Long_Float := 1.0;
   Fresnel_Half_Limit   : constant Long_Float := 1.0e17;
   Trig_Series_Limit    : constant Long_Float := 5.0;
   Hyperbolic_Limit     : constant Long_Float := 4.0;
   Aux_Start            : constant Long_Float := 1.0;
   E1_Limit             : constant Long_Float := 40.0;
   Overflow_Limit       : constant Long_Float := 800.0;
   --  Past this the hyperbolic integrals do not fit any type.

   No_Tail : constant Real_Array (1 .. 0) := [others => 0.0];

   function Finite (X : Real) return Boolean
   is (abs X <= Real'Last);

   function Bad_X (Reason : String) return Error
   is (Invalid_Input_Error ("x", Reason));

   function Clenshaw (C : Real_Array; T : Long_Float) return Long_Float;
   function Clenshaw (C : Real_Array; T : Long_Float) return Long_Float is
      B1, B2, B0 : Long_Float := 0.0;
   begin
      if C'Length = 0 then
         return 0.0;
      end if;
      for I in reverse C'First + 1 .. C'Last loop
         B0 := 2.0 * T * B1 - B2 + C (I);
         B2 := B1;
         B1 := B0;
      end loop;
      return T * B1 - B2 + C (C'First);
   end Clenshaw;

   function Fitted
     (Edges : Real_Array;
      Data  : Real_Array;
      Start : Index_Array;
      Tail  : Real_Array;
      Power : Positive;
      X     : Long_Float) return Long_Float;
   function Fitted
     (Edges : Real_Array;
      Data  : Real_Array;
      Start : Index_Array;
      Tail  : Real_Array;
      Power : Positive;
      X     : Long_Float) return Long_Float
   is
      Rows    : constant Natural := Start'Length - 1;
      Edge    : constant Long_Float := Edges (Edges'Last);
      U, Umax : Long_Float;
   begin
      for I in 0 .. Rows - 1 loop
         declare
            A : constant Long_Float := Edges (Edges'First + I);
            B : constant Long_Float := Edges (Edges'First + I + 1);
         begin
            if X < B then
               return
                 Clenshaw
                   (Data
                      (Data'First
                       + Start (Start'First + I)
                       .. Data'First + Start (Start'First + I + 1) - 1),
                    (2.0 * X - A - B) / (B - A));
            end if;
         end;
      end loop;
      case Power is
         when 1      =>
            U := 1.0 / X;
            Umax := 1.0 / Edge;

         when 2      =>
            U := (1.0 / X) * (1.0 / X);
            Umax := (1.0 / Edge) * (1.0 / Edge);

         when others =>
            declare
               A : constant Long_Float := (1.0 / X) * (1.0 / X);
               B : constant Long_Float := (1.0 / Edge) * (1.0 / Edge);
            begin
               U := A * A;
               Umax := B * B;
            end;
      end case;
      return Clenshaw (Tail, 2.0 * U / Umax - 1.0);
   end Fitted;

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

   function Copy_Sign (V, S : Long_Float) return Long_Float
   is (if S < 0.0 then -abs V else abs V);

   --  Fresnel integrals ---------------------------------------------------

   type Dd is record
      Hi, Lo : Long_Float;
   end record;

   function Two_Prod (A, B : Long_Float) return Dd;
   function Two_Prod (A, B : Long_Float) return Dd is
      function Hi_Part (X : Long_Float) return Long_Float
      is (134_217_729.0 * X - (134_217_729.0 * X - X));
      P  : constant Long_Float := A * B;
      Ah : constant Long_Float := Hi_Part (A);
      Bh : constant Long_Float := Hi_Part (B);
      Al : constant Long_Float := A - Ah;
      Bl : constant Long_Float := B - Bh;
   begin
      return (P, ((Ah * Bh - P) + Ah * Bl + Al * Bh) + Al * Bl);
   end Two_Prod;

   procedure Sin_Cos_W (X : Long_Float; Sn, Cs : out Long_Float);
   procedure Sin_Cos_W (X : Long_Float; Sn, Cs : out Long_Float) is
      --  sin and cos of pi x^2 / 2 for 0 <= x < 1e150.
      P     : constant Dd := Two_Prod (X, X);
      Hi    : constant Long_Float := 0.5 * P.Hi;
      Lo    : constant Long_Float := 0.5 * P.Lo;
      Rem2  : constant Long_Float := Hi - 2.0 * Long_Float'Floor (0.5 * Hi);
      Angle : constant Long_Float := Rem2 + Lo;
   begin
      Sn := Sin (Angle, 2.0);
      Cs := Cos (Angle, 2.0);
   end Sin_Cos_W;

   procedure Fresnel_Series (X : Long_Float; S, C : out Long_Float);
   procedure Fresnel_Series (X : Long_Float; S, C : out Long_Float) is
      W      : constant Long_Float := Pi / 2.0 * X * X;
      W2     : constant Long_Float := W * W;
      Tc, Sc : Long_Float := 1.0;
      Ts, Ss : Long_Float := W;
   begin
      Ss := W / 3.0;
      for N in 1 .. 59 loop
         declare
            M : constant Long_Float := Long_Float (2 * N);
            Q : constant Long_Float := Long_Float (4 * N);
         begin
            Tc := Tc * (-W2 / ((M - 1.0) * M));
            Sc := Sc + Tc / (Q + 1.0);
            Ts := Ts * (-W2 / (M * (M + 1.0)));
            Ss := Ss + Ts / (Q + 3.0);
            exit when
              abs Tc <= 1.0e-19 * abs Sc and then abs Ts <= 1.0e-19 * abs Ss;
         end;
      end loop;
      S := X * Ss;
      C := X * Sc;
   end Fresnel_Series;

   function Fresnel_Aux_F (X : Long_Float) return Long_Float
   is (Fitted
         (Fresnel_Edges, Fresnel_C0_Data, Fresnel_C0_Start, Fresnel_T0, 4, X)
       / (Pi * X));

   function Fresnel_Aux_G (X : Long_Float) return Long_Float
   is (Fitted
         (Fresnel_Edges, Fresnel_C1_Data, Fresnel_C1_Start, Fresnel_T1, 4, X)
       / (Pi * X)
       / (Pi * X)
       / X);

   procedure Fresnel_Pos (X : Long_Float; S, C : out Long_Float);
   procedure Fresnel_Pos (X : Long_Float; S, C : out Long_Float) is
      Sn, Cs : Long_Float;
      F, G   : Long_Float;
   begin
      if X < Fresnel_Series_Limit then
         Fresnel_Series (X, S, C);
      elsif X >= Fresnel_Half_Limit then
         S := 0.5;
         C := 0.5;
      else
         Sin_Cos_W (X, Sn, Cs);
         F := Fresnel_Aux_F (X);
         G := Fresnel_Aux_G (X);
         S := 0.5 - F * Cs - G * Sn;
         C := 0.5 + F * Sn - G * Cs;
      end if;
   end Fresnel_Pos;

   function Fresnel_C (X : Real) return R.Result is
      S, C : Long_Float;
   begin
      if not Finite (X) then
         return R.Fail (Bad_X ("must be finite"));
      end if;
      Fresnel_Pos (abs Long_Float (X), S, C);
      return To_Result (Copy_Sign (C, Long_Float (X)));
   end Fresnel_C;

   function Fresnel_S (X : Real) return R.Result is
      S, C : Long_Float;
   begin
      if not Finite (X) then
         return R.Fail (Bad_X ("must be finite"));
      end if;
      Fresnel_Pos (abs Long_Float (X), S, C);
      return To_Result (Copy_Sign (S, Long_Float (X)));
   end Fresnel_S;

   function Fresnel (X : Real) return Fresnel_Result is
      S, C : Long_Float;
   begin
      if not Finite (X) then
         return (Ok => False, Failure => Bad_X ("must be finite"));
      end if;
      Fresnel_Pos (abs Long_Float (X), S, C);
      return
        (Ok => True,
         S  => Real (Copy_Sign (S, Long_Float (X))),
         C  => Real (Copy_Sign (C, Long_Float (X))));
   end Fresnel;

   function Non_Negative (X : Real) return Boolean
   is (Finite (X) and then X >= 0.0);

   function Positive_X (X : Real) return Boolean
   is (Finite (X) and then X > 0.0);

   function Fresnel_F (X : Real) return R.Result is
      V : constant Long_Float := Long_Float (X);
   begin
      if not Non_Negative (X) then
         return R.Fail (Bad_X ("must be finite and at least 0"));
      end if;
      if V < Fresnel_Series_Limit then
         return
           To_Result
             (Fitted
                (Fsmall_Edges,
                 Fsmall_C0_Data,
                 Fsmall_C0_Start,
                 No_Tail,
                 1,
                 V));
      end if;
      return To_Result (Fresnel_Aux_F (V));
   end Fresnel_F;

   function Fresnel_G (X : Real) return R.Result is
      V : constant Long_Float := Long_Float (X);
   begin
      if not Non_Negative (X) then
         return R.Fail (Bad_X ("must be finite and at least 0"));
      end if;
      if V < Fresnel_Series_Limit then
         return
           To_Result
             (Fitted
                (Fsmall_Edges,
                 Fsmall_C1_Data,
                 Fsmall_C1_Start,
                 No_Tail,
                 1,
                 V));
      end if;
      return To_Result (Fresnel_Aux_G (V));
   end Fresnel_G;

   --  Sine, cosine and hyperbolic integrals -------------------------------

   function Trig_Aux_F (X : Long_Float) return Long_Float
   is (Fitted (Trig_Edges, Trig_C0_Data, Trig_C0_Start, Trig_T0, 2, X) / X);

   function Trig_Aux_G (X : Long_Float) return Long_Float
   is (Fitted (Trig_Edges, Trig_C1_Data, Trig_C1_Start, Trig_T1, 2, X)
       / X
       / X);

   function Trig_Series (X : Long_Float; Neg, Odd : Boolean) return Long_Float;
   function Trig_Series (X : Long_Float; Neg, Odd : Boolean) return Long_Float
   is
      --  The power series of Si (Neg, Odd), Shi (Odd), Cin (Neg) or Chin
      --  (neither). An odd series returns x times the sum.
      X2  : constant Long_Float := X * X;
      T   : Long_Float := 1.0;
      Sum : Long_Float := (if Odd then 1.0 else 0.0);
   begin
      for N in 1 .. 59 loop
         declare
            M   : constant Long_Float := Long_Float (2 * N);
            Den : constant Long_Float :=
              (if Odd then M * (M + 1.0) else (M - 1.0) * M);
            Dv  : constant Long_Float := (if Odd then M + 1.0 else M);
         begin
            T := T * (if Neg then -X2 / Den else X2 / Den);
            if Odd or else not Neg then
               Sum := Sum + T / Dv;
            else
               Sum := Sum - T / Dv;
            end if;
            exit when abs T <= 1.0e-19 * abs Sum;
         end;
      end loop;
      return (if Odd then X * Sum else Sum);
   end Trig_Series;

   function Si_Pos (X : Long_Float) return Long_Float
   is (if X < Trig_Series_Limit
       then Trig_Series (X, True, True)
       else Pi / 2.0 - Trig_Aux_F (X) * Cos (X) - Trig_Aux_G (X) * Sin (X));

   function Small_Si_Pos (X : Long_Float) return Long_Float
   is (if X < Aux_Start
       then Trig_Series (X, True, True) - Pi / 2.0
       else -Trig_Aux_F (X) * Cos (X) - Trig_Aux_G (X) * Sin (X));

   function Ci_Pos (X : Long_Float) return Long_Float
   is (if X < Aux_Start
       then Euler_Gamma + Log (X) - Trig_Series (X, True, False)
       else Trig_Aux_F (X) * Sin (X) - Trig_Aux_G (X) * Cos (X));

   function Cin_Pos (X : Long_Float) return Long_Float
   is (if X < Trig_Series_Limit
       then Trig_Series (X, True, False)
       else Euler_Gamma + Log (X) - Ci_Pos (X));

   function Hyper_Big (X, Sign : Long_Float) return Long_Float;
   function Hyper_Big (X, Sign : Long_Float) return Long_Float is
      Half : constant Long_Float := Exp (0.5 * X);
      Main : constant Long_Float :=
        Half
        * Fitted (Ei_Edges, Ei_C0_Data, Ei_C0_Start, Ei_T0, 1, X)
        / (2.0 * X)
        * Half;
   begin
      if X >= E1_Limit then
         return Main;
      end if;
      declare
         E1 : constant Ig64.R.Result := Ig64.Expint_E1 (X);
      begin
         return Main + Sign * 0.5 * (if E1.Ok then E1.Value else 0.0);
      end;
   end Hyper_Big;

   function Shi_Pos (X : Long_Float) return Long_Float
   is (if X < Hyperbolic_Limit
       then Trig_Series (X, False, True)
       else Hyper_Big (X, 1.0));

   function Chi_Pos (X : Long_Float) return Long_Float
   is (if X < Hyperbolic_Limit
       then Euler_Gamma + Log (X) + Trig_Series (X, False, False)
       else Hyper_Big (X, -1.0));

   function Sin_Integral (X : Real) return R.Result is
      V : constant Long_Float := Long_Float (X);
   begin
      if not Finite (X) then
         return R.Fail (Bad_X ("must be finite"));
      end if;
      return To_Result (Copy_Sign (Si_Pos (abs V), V));
   end Sin_Integral;

   function Sin_Integral_Si (X : Real) return R.Result is
      V : constant Long_Float := Long_Float (X);
   begin
      if not Finite (X) then
         return R.Fail (Bad_X ("must be finite"));
      end if;
      if V >= 0.0 then
         return To_Result (Small_Si_Pos (V));
      end if;
      return To_Result (-Small_Si_Pos (-V) - Pi);
   end Sin_Integral_Si;

   function Cos_Integral (X : Real) return R.Result is
   begin
      if not Positive_X (X) then
         return R.Fail (Bad_X ("must be finite and greater than 0"));
      end if;
      return To_Result (Ci_Pos (Long_Float (X)));
   end Cos_Integral;

   function Cos_Integral_Cin (X : Real) return R.Result is
      V : constant Long_Float := abs Long_Float (X);
   begin
      if not Finite (X) then
         return R.Fail (Bad_X ("must be finite"));
      end if;
      if V = 0.0 then
         return R.Success (0.0);
      end if;
      return To_Result (Cin_Pos (V));
   end Cos_Integral_Cin;

   function Sinh_Integral (X : Real) return R.Result is
      V : constant Long_Float := Long_Float (X);
   begin
      if not Finite (X) then
         return R.Fail (Bad_X ("must be finite"));
      end if;
      if abs V > Overflow_Limit then
         return
           R.Fail
             (No_Value_Error ("the result is not a finite value of the type"));
      end if;
      return To_Result (Copy_Sign (Shi_Pos (abs V), V));
   end Sinh_Integral;

   function Cosh_Integral (X : Real) return R.Result is
   begin
      if not Positive_X (X) then
         return R.Fail (Bad_X ("must be finite and greater than 0"));
      end if;
      if Long_Float (X) > Overflow_Limit then
         return
           R.Fail
             (No_Value_Error ("the result is not a finite value of the type"));
      end if;
      return To_Result (Chi_Pos (Long_Float (X)));
   end Cosh_Integral;

   function Sin_Cos_Integral (X : Real) return Sin_Cos_Result is
      V : constant Long_Float := Long_Float (X);
   begin
      if not Positive_X (X) then
         return
           (Ok      => False,
            Failure => Bad_X ("must be finite and greater than 0"));
      end if;
      return (Ok => True, Si => Real (Si_Pos (V)), Ci => Real (Ci_Pos (V)));
   end Sin_Cos_Integral;

   function Trig_Integral_F (X : Real) return R.Result is
      V : constant Long_Float := Long_Float (X);
   begin
      if not Positive_X (X) then
         return R.Fail (Bad_X ("must be finite and greater than 0"));
      end if;
      if V >= Aux_Start then
         return To_Result (Trig_Aux_F (V));
      end if;
      return To_Result (Ci_Pos (V) * Sin (V) - Small_Si_Pos (V) * Cos (V));
   end Trig_Integral_F;

   function Trig_Integral_G (X : Real) return R.Result is
      V : constant Long_Float := Long_Float (X);
   begin
      if not Positive_X (X) then
         return R.Fail (Bad_X ("must be finite and greater than 0"));
      end if;
      if V >= Aux_Start then
         return To_Result (Trig_Aux_G (V));
      end if;
      return To_Result (-Ci_Pos (V) * Cos (V) - Small_Si_Pos (V) * Sin (V));
   end Trig_Integral_G;

end Ricemath_Special.Fresnel_Trig;
