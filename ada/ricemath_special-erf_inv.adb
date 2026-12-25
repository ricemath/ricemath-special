with Ada.Numerics;
with Ada.Numerics.Generic_Elementary_Functions;
with Ada.Numerics.Long_Elementary_Functions;

package body Ricemath_Special.Erf_Inv
  with SPARK_Mode => Off
is

   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);

   package Long_Math renames Ada.Numerics.Long_Elementary_Functions;

   Max_Steps : constant := 100;

   Frac_2_Sqrt_Pi : constant Real :=
     Real (2.0 / Long_Math.Sqrt (Ada.Numerics.Pi));

   Sqrt_2 : constant Real := Math.Sqrt (2.0);

   function Big (V : Real) return Real
   is (V);
   pragma No_Inline (Big);
   --  Not static, so that Infinity is not folded at compile time.

   function Infinity return Real
   is (Big (Real'Last) * 2.0);

   Max_Log : constant Real := Math.Log (Real'Last);

   function Exp (V : Real) return Real
   is (if V > Max_Log then Infinity else Math.Exp (V));

   function Finite (V : Real) return Boolean
   is (abs V <= Real'Last);

   function Value (Y : Real) return R.Result;
   --  Match Rust error::value after the calculation.

   function Value (Y : Real) return R.Result is
   begin
      if Finite (Y) then
         return R.Success (Y);
      end if;
      return
        R.Fail
          (No_Value_Error ("the result is not a finite value of the type"));
   end Value;

   function Check_Range (Name : String; V, Lo, Hi : Real) return R.Result;
   --  Success (0.0) when V is finite and in [Lo, Hi]; else Invalid_Input.

   function Check_Range (Name : String; V, Lo, Hi : Real) return R.Result is
   begin
      if Finite (V) and then V >= Lo and then V <= Hi then
         return R.Success (0.0);
      end if;
      return
        R.Fail
          (Invalid_Input_Error
             (Name, "must be finite and inside the domain of the function"));
   end Check_Range;

   function Infinite_Inverse return R.Result
   is (R.Fail
         (No_Value_Error
            ("the inverse is infinite at the end of the domain")));

   function Exp_M1 (V : Real) return Real;
   --  exp(v) - 1, the Goldberg form.

   function Exp_M1 (V : Real) return Real is
      U : constant Real := Exp (V);
   begin
      if U = 1.0 then
         return V;
      elsif U - 1.0 = -1.0 then
         return -1.0;
      end if;
      return (U - 1.0) * V / Math.Log (U);
   end Exp_M1;

   type Kinds is (Erf_Kind, Erfc_Kind, Log_Kind);

   type Problem is record
      Kind : Kinds := Erf_Kind;
      Q    : Real := 0.0;
      --  p for Erf_Kind, q for Erfc_Kind, ln_p for Log_Kind.
      Ln_Q : Real := 0.0;
   end record;

   type Sample (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Y, Yp : Real := 0.0;

         when False =>
            Failure : Error;
      end case;
   end record;

   function Exp_Ln_Q_X2 (Q, Ln_Q, V : Real) return Real;
   --  exp(ln q + x^2); the product q exp(x^2) when it is finite.

   function Exp_Ln_Q_X2 (Q, Ln_Q, V : Real) return Real is
      A          : constant Real := V * V;
      By_Product : constant Real := Q * Exp (A);
   begin
      if Finite (By_Product) then
         return By_Product;
      end if;
      return Exp (Ln_Q + A);
   end Exp_Ln_Q_X2;

   function Sample_At (Pb : Problem; V : Real) return Sample;

   function Sample_At (Pb : Problem; V : Real) return Sample is
   begin
      case Pb.Kind is
         when Erf_Kind  =>
            declare
               F : constant R.Result := X.E.Erf (V);
            begin
               if not F.Ok then
                  return (Ok => False, Failure => F.Failure);
               end if;
               return
                 (Ok => True,
                  Y  => F.Value - Pb.Q,
                  Yp => Frac_2_Sqrt_Pi * Exp (-(V * V)));
            end;

         when Erfc_Kind =>
            declare
               F : constant R.Result := X.Erfcx (V);
            begin
               if not F.Ok then
                  return (Ok => False, Failure => F.Failure);
               end if;
               declare
                  E : constant Real := Exp_Ln_Q_X2 (Pb.Q, Pb.Ln_Q, V);
                  G : constant Real := F.Value - E;
               begin
                  return
                    (Ok => True, Y => G, Yp => 2.0 * V * G - Frac_2_Sqrt_Pi);
               end;
            end;

         when Log_Kind  =>
            declare
               F : constant R.Result := X.Ln_Normal_Cdf (V);
            begin
               if not F.Ok then
                  if F.Failure.Kind = No_Value then
                     --  Overflow of the negative log CDF puts this sample
                     --  below the root.
                     return (Ok => True, Y => -Real'Last, Yp => 0.0);
                  end if;
                  return (Ok => False, Failure => F.Failure);
               end if;
               declare
                  Slope : constant Real :=
                    Exp
                      (-(V * 0.5) * V
                       - Math.Log (2.0 * Real (Ada.Numerics.Pi)) * 0.5
                       - F.Value);
               begin
                  return (Ok => True, Y => F.Value - Pb.Q, Yp => Slope);
               end;
            end;
      end case;
   end Sample_At;

   function Newton_Solve
     (Pb : Problem; Lo0, Hi0 : Real; Start : Real; Rising : Boolean)
      return R.Result;
   --  Root of the sample on (Lo0, Hi0). A Newton step that leaves the
   --  bracket, or a derivative that is not finite and nonzero, is replaced
   --  by the midpoint.

   function Newton_Solve
     (Pb : Problem; Lo0, Hi0 : Real; Start : Real; Rising : Boolean)
      return R.Result
   is
      Limit : constant Real := 4.0 * Real'Epsilon;
      Lo    : Real := Lo0;
      Hi    : Real := Hi0;
      V     : Real := Start;
      Steps : Natural := 0;
   begin
      while Steps < Max_Steps loop
         Steps := Steps + 1;
         if not (Finite (V) and then Lo < V and then V < Hi) then
            exit;
         end if;
         declare
            S    : constant Sample := Sample_At (Pb, V);
            Next : Real := Real'First;
            Have : Boolean := False;
         begin
            if not S.Ok then
               return R.Fail (S.Failure);
            end if;
            if S.Y = 0.0 then
               return Value (V);
            end if;
            if Finite (S.Y) then
               if (S.Y > 0.0) = Rising then
                  Hi := V;
               else
                  Lo := V;
               end if;
               if Finite (S.Yp) and then S.Yp /= 0.0 then
                  declare
                     Trial : constant Real := V + (-S.Y / S.Yp);
                  begin
                     if Trial = V
                       or else (Finite (Trial)
                                and then Trial > Lo
                                and then Trial < Hi)
                     then
                        Next := Trial;
                        Have := True;
                     end if;
                  end;
               end if;
            end if;
            if not Have then
               Next := (Lo + Hi) * 0.5;
               if not (Next > Lo and then Next < Hi) then
                  if Finite (S.Y) then
                     return Value (V);
                  end if;
                  exit;
               end if;
            end if;
            declare
               Moved : constant Real := abs (Next - V);
            begin
               V := Next;
               if Moved <= Limit * abs V then
                  return Value (V);
               end if;
            end;
         end;
      end loop;
      return R.Fail (No_Convergence_Error ("inverse root"));
   end Newton_Solve;

   function Solve_Erf (P : Real) return R.Result;

   function Solve_Erf (P : Real) return R.Result is
   begin
      return
        Newton_Solve
          ((Kind => Erf_Kind, Q => P, Ln_Q => 0.0),
           0.0,
           1.0,
           P / Frac_2_Sqrt_Pi,
           True);
   end Solve_Erf;

   function Solve_Erfc (Q : Real) return R.Result;

   function Solve_Erfc (Q : Real) return R.Result is
      Ln_Q : constant Real := Math.Log (Q);
      S    : constant Real := Math.Sqrt (-Ln_Q);
   begin
      return
        Newton_Solve
          ((Kind => Erfc_Kind, Q => Q, Ln_Q => Ln_Q),
           0.0,
           2.0 * S + 1.0,
           S,
           False);
   end Solve_Erfc;

   function Negate (F : R.Result) return R.Result;

   function Negate (F : R.Result) return R.Result is
   begin
      if not F.Ok then
         return F;
      end if;
      return Value (-F.Value);
   end Negate;

   function Erf_Inv (P : Real) return R.Result is
      C : constant R.Result := Check_Range ("p", P, -1.0, 1.0);
   begin
      if not C.Ok then
         return C;
      end if;
      if P = 1.0 or else P = -1.0 then
         return Infinite_Inverse;
      end if;
      if P = 0.0 then
         return Value (0.0);
      end if;
      if P < 0.0 then
         return Negate (Erf_Inv (-P));
      end if;
      if P <= 0.5 then
         return Solve_Erf (P);
      end if;
      return Erfc_Inv (1.0 - P);
   end Erf_Inv;

   function Erfc_Inv (Q : Real) return R.Result is
      C : constant R.Result := Check_Range ("q", Q, 0.0, 2.0);
   begin
      if not C.Ok then
         return C;
      end if;
      if Q = 0.0 or else Q = 2.0 then
         return Infinite_Inverse;
      end if;
      if Q = 1.0 then
         return Value (0.0);
      end if;
      if Q > 1.0 then
         return Negate (Erfc_Inv (2.0 - Q));
      end if;
      if Q >= 0.5 then
         return Erf_Inv (1.0 - Q);
      end if;
      return Solve_Erfc (Q);
   end Erfc_Inv;

   function Normal_Quantile (P : Real) return R.Result is
      C : constant R.Result := Check_Range ("p", P, 0.0, 1.0);
   begin
      if not C.Ok then
         return C;
      end if;
      if P = 0.0 or else P = 1.0 then
         return Infinite_Inverse;
      end if;
      if P < 0.5 then
         declare
            F : constant R.Result := Erfc_Inv (2.0 * P);
         begin
            return (if F.Ok then Value (-Sqrt_2 * F.Value) else F);
         end;
      end if;
      declare
         F : constant R.Result := Erf_Inv (2.0 * P - 1.0);
      begin
         return (if F.Ok then Value (Sqrt_2 * F.Value) else F);
      end;
   end Normal_Quantile;

   function Normal_Quantile_Upper (Q : Real) return R.Result is
      C : constant R.Result := Check_Range ("q", Q, 0.0, 1.0);
   begin
      if not C.Ok then
         return C;
      end if;
      return Negate (Normal_Quantile (Q));
   end Normal_Quantile_Upper;

   function Ln_Normal_Quantile (Ln_P : Real) return R.Result is
      C : constant R.Result := Check_Range ("ln_p", Ln_P, -Real'Last, 0.0);
   begin
      if not C.Ok then
         return C;
      end if;
      if Ln_P = 0.0 then
         return Infinite_Inverse;
      end if;
      if Ln_P > -Math.Log (2.0) then
         return Normal_Quantile_Upper (-Exp_M1 (Ln_P));
      end if;
      declare
         P : constant Real := Exp (Ln_P);
      begin
         if P >= Real'Model_Small then
            return Normal_Quantile (P);
         end if;
      end;
      --  Split the square root to avoid overflowing -2 ln_p.
      declare
         S : constant Real := Math.Sqrt (-Ln_P);
      begin
         return
           Newton_Solve
             ((Kind => Log_Kind, Q => Ln_P, Ln_Q => 0.0),
              -2.0 * S - 1.0,
              0.0,
              -Sqrt_2 * S,
              True);
      end;
   end Ln_Normal_Quantile;

end Ricemath_Special.Erf_Inv;
