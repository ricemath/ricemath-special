with AUnit.Assertions;
with Ada.Strings.Unbounded;
with Ada.Numerics.Generic_Elementary_Functions;
with Fixture_Reader;
with Ricemath_Special.Beta;
with Ricemath_Special.Gamma;
with Ricemath_Special.Gamma_Ratio;

procedure Gamma_Tests with SPARK_Mode => Off is
   --  Float arithmetic is tested, not proved.
   use Ricemath_Special;
   use Fixture_Reader;
   use Ada.Strings.Unbounded;

   generic
      type Real is digits <>;
   procedure Run (Path : String);

   procedure Run (Path : String) is
      package G is new Ricemath_Special.Gamma (Real);
      package B is new Ricemath_Special.Beta (G);
      package Q is new Ricemath_Special.Gamma_Ratio (G, B);
      package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
      Data  : constant Read_Result := Read (Path);
      Count : Natural := 0;
      type Inputs is array (Positive range <>) of Real;

      procedure Check (Good : Boolean; Why : String) is
      begin
         AUnit.Assertions.Assert (Good, Path & ": " & Why);
      end Check;

      function Call (Name : String; A, X : Real) return G.R.Result is
      begin
         if Name = "gamma" then
            return G.Gamma (A);
         elsif Name = "ln_gamma" then
            return G.Ln_Gamma (A);
         elsif Name = "gamma_sign" then
            return G.Gamma_Sign (A);
         elsif Name = "beta" then
            return B.Beta (A, X);
         elsif Name = "ln_beta" then
            return B.Ln_Beta (A, X);
         elsif Name = "gamma_ratio" then
            return Q.Gamma_Ratio (A, X);
         end if;
         return Q.Pochhammer (A, X);
      end Call;

      function Wanted (Name : String) return Boolean
      is (Name
          in "gamma"
           | "ln_gamma"
           | "gamma_sign"
           | "beta"
           | "ln_beta"
           | "gamma_ratio"
           | "pochhammer");

      function Close (X, Y : Real; Ulps : Long_Float) return Boolean
      is (abs (Long_Float (X) - Long_Float (Y))
          <= Ulps * Long_Float (Real'Epsilon) * abs Long_Float (Y));
   begin
      --  Given the fixture rows of these functions, when replayed, then
      --  every value is within k * eps * scale and every error row has the
      --  error kind and input name. Scenario: Run in gamma_tests.adb.
      Check (Data.Ok, "fixture read");
      for Row of Data.Data.Rows loop
         declare
            Name : constant String :=
              To_String (Row (Col (Data.Data, "function")));
         begin
            if Wanted (Name) then
               Count := Count + 1;
               declare
                  function Field (Key : String) return String
                  is (To_String (Row (Col (Data.Data, Key))));
                  function N (Key : String) return Long_Float
                  is (Num (Field (Key)));
                  A   : constant Real := Real (Num (To_String (Row (2))));
                  X   : constant Real :=
                    (if To_String (Row (3)) = "-"
                     then 1.0
                     else Real (Num (To_String (Row (3)))));
                  Got : constant G.R.Result := Call (Name, A, X);
                  Err : constant String := Field ("error");
               begin
                  if Err /= "-" then
                     Check (not Got.Ok, Name & " expected " & Err);
                     if Err = "NoValue" then
                        Check (Got.Failure.Kind = No_Value, Name & Err);
                     else
                        Check
                          (Got.Failure.Kind = Invalid_Input
                           and then "InvalidInput:"
                                    & To_String (Got.Failure.Name)
                                    = Err,
                           Name & Err);
                     end if;
                  else
                     Check (Got.Ok, Name & " unexpected error");
                     declare
                        Bound : constant Long_Float :=
                          N ("k") * Long_Float (Real'Epsilon) * N ("scale");
                        Y     : constant Long_Float := Long_Float (Got.Value);
                     begin
                        Check (abs (Y - N ("o")) <= Bound, Name & " O");
                        if Field ("x") /= "-" then
                           Check
                             (abs (Y - N ("x"))
                              <= Bound + abs (N ("x") - N ("o")),
                              Name & " X");
                        end if;
                     end;
                  end if;
               end;
            end if;
         end;
      end loop;
      Check (Count > 0, "rows found");

      --  Given the Rust unit tests of gamma, when ported, then they hold.
      --  Shift at the recurrence threshold.
      Check (G.Shift (10.0) = 0 and G.Shift (9.5) = 1, "shift 10, 9.5");
      Check (G.Shift (1.0) = 9 and G.Shift (0.5) = 10, "shift 1, 0.5");
      Check (G.Shift (Real'Succ (0.0)) = 10, "shift tiny");
      --  The zeros of sin_pi and cos_pi are exact.
      for V of Inputs'[-7.0, -2.0, -1.0, 0.0, 1.0, 3.0, 1.0e6] loop
         Check (G.Sin_Pi (V) = 0.0, "sin_pi zero");
         Check (G.Cos_Pi (V + 0.5) = 0.0, "cos_pi zero");
      end loop;
      Check (Close (G.Sin_Pi (0.5), 1.0, 1.0), "sin_pi half");
      Check (Close (G.Sin_Pi (-2.5), -1.0, 1.0), "sin_pi -2.5");
      Check (Close (G.Cos_Pi (2.0), 1.0, 1.0), "cos_pi 2");
      Check (G.Ln_Gamma_1p (0.0) = 0.0, "ln_gamma_1p zero");
      Check (Close (G.Ln_Gamma_1p (1.0) + 1.0, 1.0, 2.0), "ln Gamma(2) is 0");
      --  Gamma(11) / Gamma(10) = 10, and the factorials are near exact.
      Check
        (Close
           (G.Ln_Gamma_Difference (10.0, 1.0),
            G.Ln_Gamma_Core (11.0) - G.Ln_Gamma_Core (10.0),
            64.0),
         "ln_gamma_difference");
      declare
         F : Real := 1.0;
      begin
         for K in 1 .. (if Real'Digits > 8 then 20 else 10) loop
            Check (Close (G.Gamma_Core (Real (K)), F, 16.0), "factorial");
            F := F * Real (K);
         end loop;
      end;
      Check (G.Gamma_Core (G.Gamma_Limit + 0.5) > Real'Last, "overflow");
      Check (G.Gamma_Sign (-0.5).Value = -1.0, "sign -0.5");
      Check (G.Gamma_Sign (-1.5).Value = 1.0, "sign -1.5");
      Check (not G.Gamma_Sign (-2.0).Ok, "sign at a pole");
      --  Given the Rust test of gamma_ratio, then the difference path is
      --  taken at the threshold.
      Check
        (Close (Q.Gamma_Ratio (11.0, 10.0).Value, 10.0, 16.0), "ratio 11 10");
      Check (Close (Q.Pochhammer (3.0, 2.0).Value, 12.0, 16.0), "poch 3 2");
      Check (Q.Binomial (5.0, 2.0).Value = 10.0, "binomial 5 2");
      Check
        (Close (Q.Ln_Binomial (5.0, 2.0).Value, Math.Log (10.0), 16.0),
         "ln binomial 5 2");
      Check
        (Close (Q.Ln_Pochhammer (3.0, 2.0).Value, Math.Log (12.0), 16.0),
         "ln poch 3 2");
   end Run;

   procedure Run64 is new Run (Long_Float);
   procedure Run32 is new Run (Float);
begin
   Run64 ("tests/fixtures/values.tsv");
   Run32 ("tests/fixtures/values_f32.tsv");
end Gamma_Tests;
