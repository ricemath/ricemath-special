with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Special.Gamma;
with Ricemath_Special.Incomplete_Gamma;

package body Ricemath_Special.Gamma_Inv
  with SPARK_Mode => Off
is

   subtype F64 is Long_Float;

   package W is new Ricemath_Special.Gamma (F64);
   package Ig is new Ricemath_Special.Incomplete_Gamma (W);
   package Math is new Ada.Numerics.Generic_Elementary_Functions (F64);

   Four : constant F64 := 4.0;
   function Big (X : F64) return F64
   is (X);
   pragma No_Inline (Big);
   --  Not static, so that Infinity is not folded at compile time.

   function Infinity return F64
   is (Big (F64'Last) * 2.0);

   function Exp (X : F64) return F64
   is (if X > 709.78 then Infinity else Math.Exp (X));

   function Ln (X : F64) return F64
   is (if X > 0.0 then Math.Log (X) else -Infinity);

   function Finite (X : F64) return Boolean
   is (abs X <= F64'Last);

   type Pair (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Lo, Hi : F64 := 0.0;

         when False =>
            Failure : Error;
      end case;
   end record;

   function Residual
     (A, X, Log_Target : F64; Lower : Boolean) return W.R.Result;
   --  The signed residual ln(tail(x)) - ln(target), positive when x is high.

   function Residual
     (A, X, Log_Target : F64; Lower : Boolean) return W.R.Result
   is
      T : constant Ig.Tails := Ig.Gamma_Pq (A, X);
   begin
      if not T.Ok then
         return W.R.Fail (T.Failure);
      end if;
      declare
         R0 : constant F64 := Ln (if Lower then T.P else T.Q) - Log_Target;
      begin
         return W.R.Success (if Lower then R0 else -R0);
      end;
   end Residual;

   function Bracket
     (A, Log_Target : F64; Lower : Boolean; Min_X : F64) return Pair;
   --  A span [lo, hi] with a sign change; equal ends are an exact root.

   function Bracket
     (A, Log_Target : F64; Lower : Boolean; Min_X : F64) return Pair
   is
      X      : constant F64 := F64'Max (A, 1.0);
      First  : constant W.R.Result := Residual (A, X, Log_Target, Lower);
      Lo, Hi : F64 := X;
   begin
      if not First.Ok then
         return (Ok => False, Failure => First.Failure);
      elsif First.Value = 0.0 then
         return (Ok => True, Lo => X, Hi => X);
      end if;
      for Step in 1 .. 2000 loop
         declare
            Next : constant F64 :=
              (if First.Value < 0.0
               then F64'Min (Hi * Four, F64'Last)
               else F64'Max (Lo / Four, Min_X));
            Res  : constant W.R.Result :=
              Residual (A, Next, Log_Target, Lower);
         begin
            if not Res.Ok then
               return (Ok => False, Failure => Res.Failure);
            elsif First.Value >= 0.0
              and then Next = Min_X
              and then Res.Value > 0.0
            then
               return (Ok => True, Lo => 0.0, Hi => 0.0);
            elsif Res.Value = 0.0 then
               return (Ok => True, Lo => Next, Hi => Next);
            elsif (Res.Value < 0.0) /= (First.Value < 0.0) then
               return
                 (if First.Value < 0.0
                  then (Ok => True, Lo => Lo, Hi => Next)
                  else (Ok => True, Lo => Next, Hi => Hi));
            elsif First.Value < 0.0 and then Next = F64'Last then
               return
                 (Ok      => False,
                  Failure =>
                    No_Value_Error ("the inverse exceeds the finite range"));
            end if;
            Lo := Next;
            Hi := Next;
         end;
      end loop;
      return
        (Ok      => False,
         Failure =>
           No_Convergence_Error
             ("the inverse gamma bracket reached its step limit"));
   end Bracket;

   function Correct
     (A, X, Step, Log_Target : F64;
      Lower                  : Boolean;
      Best_X, Best_Error     : F64;
      Check                  : Boolean) return W.R.Result;
   --  The small logarithmic correction of x, kept when it lowers the error.

   function Correct
     (A, X, Step, Log_Target : F64;
      Lower                  : Boolean;
      Best_X, Best_Error     : F64;
      Check                  : Boolean) return W.R.Result
   is
      Corrected : constant F64 := X * Exp (-Step);
   begin
      if Check and then not (Finite (Corrected) and then Corrected > 0.0) then
         return W.Value (Best_X);
      end if;
      declare
         Res : constant W.R.Result :=
           Residual (A, Corrected, Log_Target, Lower);
      begin
         if not Res.Ok then
            return Res;
         end if;
         return
           W.Value (if abs Res.Value < Best_Error then Corrected else Best_X);
      end;
   end Correct;

   function Solve
     (A, Target : F64; Lower : Boolean; Min_X : F64) return W.R.Result;
   --  The root of tail(x) = target by Newton steps in ln x in a bracket.

   function Solve
     (A, Target : F64; Lower : Boolean; Min_X : F64) return W.R.Result
   is
      Log_Target : constant F64 := Ln (Target);
      Span       : constant Pair := Bracket (A, Log_Target, Lower, Min_X);
   begin
      if not Span.Ok then
         return W.R.Fail (Span.Failure);
      elsif Span.Lo = Span.Hi then
         return W.Value (Span.Lo);
      end if;
      declare
         Lt         : F64 := Ln (Span.Lo);
         Ht         : F64 := Ln (Span.Hi);
         T          : F64 := (Lt + Ht) * 0.5;
         Lg         : constant F64 := W.Ln_Gamma_Core (A);
         Best_X     : F64 := Exp (T);
         Best_Error : F64 := Infinity;
      begin
         for Count in 1 .. 200 loop
            declare
               X  : constant F64 := Exp (T);
               Pq : constant Ig.Tails := Ig.Gamma_Pq (A, X);
            begin
               if not Pq.Ok then
                  return W.R.Fail (Pq.Failure);
               end if;
               declare
                  Log_V : constant F64 := Ln (if Lower then Pq.P else Pq.Q);
                  D     : constant F64 := Log_V - Log_Target;
                  Res   : constant F64 := (if Lower then D else -D);
                  --  x times the density is the slope in ln x.
                  Slope : constant F64 := Exp (A * T - X - Lg - Log_V);
                  Step  : constant F64 := Res / Slope;
                  Next  : F64;
               begin
                  if abs Res < Best_Error then
                     Best_Error := abs Res;
                     Best_X := X;
                  end if;
                  if Res = 0.0 then
                     return W.Value (X);
                  elsif Res < 0.0 then
                     Lt := T;
                  else
                     Ht := T;
                  end if;
                  if Finite (Step) and then abs Step <= Four * F64'Epsilon then
                     return
                       Correct
                         (A,
                          X,
                          Step,
                          Log_Target,
                          Lower,
                          Best_X,
                          Best_Error,
                          False);
                  end if;
                  Next := T - Step;
                  if not Finite (Next) or else Next <= Lt or else Next >= Ht
                  then
                     Next := (Lt + Ht) * 0.5;
                  end if;
                  if abs (Next - T) <= Four * F64'Epsilon then
                     return
                       Correct
                         (A,
                          X,
                          Step,
                          Log_Target,
                          Lower,
                          Best_X,
                          Best_Error,
                          True);
                  end if;
                  T := Next;
               end;
            end;
         end loop;
      end;
      return
        W.R.Fail
          (No_Convergence_Error
             ("the inverse gamma Newton iteration reached its step limit"));
   end Solve;

   function Inverse (A, Prob : Real; Lower : Boolean) return R.Result;
   --  Shared checks and the smaller-tail choice of both inverses.

   function Inverse (A, Prob : Real; Lower : Boolean) return R.Result is
      Name : constant String := (if Lower then "p" else "q");
      Edge : constant Real := (if Lower then 0.0 else 1.0);
   begin
      if not W.Check_Positive ("a", F64 (A)) then
         return R.Fail (W.Bad_Positive ("a").Failure);
      elsif not (abs Prob <= Real'Last
                 and then Prob >= 0.0
                 and then Prob <= 1.0)
      then
         return
           R.Fail
             (Invalid_Input_Error
                (Name,
                 "must be finite and inside the domain of the function"));
      elsif Prob = Edge then
         return R.Success (0.0);
      elsif Prob = 1.0 - Edge then
         return
           R.Fail
             (No_Value_Error ("the inverse is infinite at this endpoint"));
      end if;
      declare
         Half   : constant Boolean := Prob <= 0.5;
         Target : constant F64 :=
           (if Half then F64 (Prob) else 1.0 - F64 (Prob));
         Min_X  : constant F64 := F64 (Real'Model_Small) * F64 (Real'Epsilon);
         Root   : constant W.R.Result :=
           Solve (F64 (A), Target, Lower = Half, Min_X);
      begin
         if not Root.Ok then
            return R.Fail (Root.Failure);
         elsif abs Root.Value > F64 (Real'Last) then
            return
              R.Fail
                (No_Value_Error
                   ("the result is not a finite value of the type"));
         end if;
         return R.Success (Real (Root.Value));
      end;
   end Inverse;

   function Gamma_P_Inv (A, P : Real) return R.Result
   is (Inverse (A, P, True));

   function Gamma_Q_Inv (A, Q : Real) return R.Result
   is (Inverse (A, Q, False));

end Ricemath_Special.Gamma_Inv;
