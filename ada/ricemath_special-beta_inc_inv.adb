with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Special.Beta_Inc_Inv
  with SPARK_Mode => Off
is

   use type Real;

   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);

   Four : constant Real := 4.0;

   function Finite (X : Real) return Boolean
   is (abs X <= Real'Last);

   function Next_Point (Lo, Hi, Newton : Real) return Real;
   --  The next point: the Newton step inside the bracket, else a bisection.

   function Next_Point (Lo, Hi, Newton : Real) return Real is
      Floor_Lo : constant Real :=
        Real'Max (Lo, Real'Model_Small * Real'Epsilon);
   begin
      if Finite (Newton) and then Newton > Lo and then Newton < Hi then
         return Newton;
      elsif Hi > Four * Floor_Lo then
         return Math.Exp ((Math.Log (Floor_Lo) + Math.Log (Hi)) * 0.5);
      end if;
      return Lo + (Hi - Lo) * 0.5;
   end Next_Point;

   function Solve_Coordinate
     (A, B, Target : Real; Reflected : Boolean) return R.Result
   is
      Lnb   : constant Real :=
        G.Ln_Gamma_Core (A) + G.Ln_Gamma_Core (B) - G.Ln_Gamma_Core (A + B);
      Tiny  : constant Real := Real'Model_Small * Real'Epsilon;
      Tail  : constant Real := (if Reflected then 1.0 - Target else Target);
      X     : Real;
      Lo    : Real := 0.0;
      Hi    : Real := 1.0;
      Count : Natural := 0;
   begin
      if not Finite (Lnb) then
         return G.Value (Lnb);
      end if;
      --  I_x ~ x^a / (a B(a, b)) as x tends to zero.
      X :=
        Real'Min
          (Real'Max
             (Math.Exp ((Math.Log (Tail) + Math.Log (A) + Lnb) / A), Tiny),
           1.0 - Real'Epsilon);
      while Count < 300 loop
         Count := Count + 1;
         declare
            Forward : constant R.Result := Ib.Beta_Inc (A, B, X);
         begin
            if not Forward.Ok then
               return Forward;
            end if;
            declare
               Prob        : constant Real :=
                 (if Reflected then 1.0 - Forward.Value else Forward.Value);
               Residual    : constant Real := Prob / Target - 1.0;
               Log_Density : constant Real :=
                 (A - 1.0) * Math.Log (X) + (B - 1.0) * G.Ln_1p (-X) - Lnb;
               Step        : constant Real :=
                 Residual * Math.Exp (Math.Log (Target) - Log_Density);
               Newton      : constant Real :=
                 (if Reflected then X + Step else X - Step);
               Next        : Real;
            begin
               if Residual = 0.0 then
                  return R.Success (X);
               elsif (Residual < 0.0) = Reflected then
                  Hi := X;
               else
                  Lo := X;
               end if;
               if Finite (Step) and then abs Step <= Four * Real'Epsilon * X
               then
                  return R.Success (X);
               end if;
               Next := Next_Point (Lo, Hi, Newton);
               if abs (Next - X) <= Four * Real'Epsilon * X then
                  return R.Success (Next);
               end if;
               X := Next;
            end;
         end;
      end loop;
      return
        R.Fail
          (No_Convergence_Error
             ("the inverse incomplete beta root solver exceeded 300 steps"));
   end Solve_Coordinate;

   function Solve (A, B, Target : Real) return Solved is
      Edge      : constant R.Result := Ib.Beta_Inc (A, B, 1.0 - Real'Epsilon);
      Reflected : Boolean;
   begin
      if not Edge.Ok then
         return (Ok => False, Failure => Edge.Failure);
      end if;
      Reflected := Edge.Value < Target;
      declare
         Root : constant R.Result :=
           (if Reflected
            then Solve_Coordinate (B, A, Target, True)
            else Solve_Coordinate (A, B, Target, False));
      begin
         if not Root.Ok then
            return (Ok => False, Failure => Root.Failure);
         end if;
         return
           (if Reflected
            then (Ok => True, X => 1.0 - Root.Value, Y => Root.Value)
            else (Ok => True, X => Root.Value, Y => 1.0 - Root.Value));
      end;
   end Solve;

   function Beta_Inc_Inv (A, B, P : Real) return R.Result is
   begin
      if not G.Check_Positive ("a", A) then
         return G.Bad_Positive ("a");
      elsif not G.Check_Positive ("b", B) then
         return G.Bad_Positive ("b");
      elsif not (Finite (P) and then P >= 0.0 and then P <= 1.0) then
         return
           R.Fail
             (Invalid_Input_Error
                ("p", "must be finite and inside the domain of the function"));
      elsif P = 0.0 or else P = 1.0 then
         return R.Success (P);
      end if;
      declare
         S : constant Solved :=
           (if P <= 0.5 then Solve (A, B, P) else Solve (B, A, 1.0 - P));
      begin
         if not S.Ok then
            return R.Fail (S.Failure);
         end if;
         return G.Value (if P <= 0.5 then S.X else S.Y);
      end;
   end Beta_Inc_Inv;

end Ricemath_Special.Beta_Inc_Inv;
