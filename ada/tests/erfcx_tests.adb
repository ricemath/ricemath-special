with AUnit.Assertions;
with Ada.Strings.Unbounded;
with Ada.Numerics.Generic_Elementary_Functions;
with Fixture_Reader;
with Ricemath_Special.Erfcx;

procedure Erfcx_Tests with SPARK_Mode => Off is
   --  Float arithmetic is tested, not proved.
   use Ricemath_Special;
   use Fixture_Reader;
   use Ada.Strings.Unbounded;
   generic
      type Real is digits <>;
   procedure Run (Path : String; Extra : Boolean);

   procedure Run (Path : String; Extra : Boolean) is
      package E is new Ricemath_Special.Erfcx (Real);
      package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
      Data  : constant Read_Result := Read (Path);
      Count : Natural := 0;
      type Inputs is array (Positive range <>) of Real;
      procedure Check (Good : Boolean; Why : String) is
      begin
         AUnit.Assertions.Assert (Good, Path & ": " & Why);
      end Check;
      function Call (Name : String; X : Real) return E.R.Result is
      begin
         if Name = "erfcx" then
            return E.Erfcx (X);
         elsif Name = "dawson" then
            return E.Dawson (X);
         elsif Name = "erfi" then
            return E.Erfi (X);
         elsif Name = "ln_erfc" then
            return E.Ln_Erfc (X);
         elsif Name = "normal_cdf" then
            return E.Normal_Cdf (X);
         else
            return E.Ln_Normal_Cdf (X);
         end if;
      end Call;
   begin
      --  Given both fixture precisions, when replayed, then O and X bounds
      --  and error kinds and names hold. Scenario: Run in erfcx_tests.adb.
      Check (Data.Ok, "fixture read");
      for Row of Data.Data.Rows loop
         declare
            Name : constant String :=
              To_String (Row (Col (Data.Data, "function")));
         begin
            if (not Extra and then (Name = "erfcx" or Name = "dawson"))
              or else Extra
            then
               Count := Count + 1;
               declare
                  X   : constant Real := Real (Num (To_String (Row (2))));
                  Got : constant E.R.Result := Call (Name, X);
                  Err : constant String :=
                    To_String (Row (Col (Data.Data, "error")));
                  function N (Key : String) return Long_Float
                  is (Num (To_String (Row (Col (Data.Data, Key)))));
               begin
                  if Err /= "-" then
                     Check (not Got.Ok, Name & " expected " & Err);
                     if Err = "NoValue" then
                        Check (Got.Failure.Kind = No_Value, Name & Err);
                     else
                        Check
                          (Got.Failure.Kind = Invalid_Input
                           and then To_String (Got.Failure.Name) = "x",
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
                        if To_String (Row (Col (Data.Data, "x"))) /= "-" then
                           Check
                             (abs (Y - N ("x"))
                              <= Bound
                                 + (if Extra
                                    then 0.0
                                    else abs (N ("x") - N ("o"))),
                              Name & " X");
                        end if;
                     end;
                  end if;
               end;
            end if;
         end;
      end loop;
      Check (Count > 0, "rows found");
      --  Given both types, when evaluated, then Rust identities hold.
      Check (E.Erfcx (0.0).Value = 1.0, "erfcx zero");
      Check (E.Dawson (0.0).Value = 0.0, "dawson zero");
      for X of Inputs'[1.0e-10, 0.5, 3.0, 7.0, 1.0e4] loop
         Check (E.Dawson (-X).Value = -E.Dawson (X).Value, "Dawson odd");
      end loop;
      Check
        (abs (2.0 * 1.0e4 * E.Dawson (1.0e4).Value - 1.0)
         <= Real'Max (1.0e-7, 2.0 * Real'Epsilon),
         "Dawson tail");
      Check
        (abs (1.0e4
              * E.Erfcx (1.0e4).Value
              * Math.Sqrt (Real (Ada.Numerics.Pi))
              - 1.0)
         <= Real'Max (1.0e-8, 2.0 * Real'Epsilon),
         "erfcx tail");
      for X of Inputs'[0.0, 0.1, 0.5, 1.5, 6.0, 8.0] loop
         Check (E.Erfi (-X).Value = -E.Erfi (X).Value, "erfi odd");
         Check
           (abs (E.Normal_Cdf (X).Value + E.Normal_Cdf (-X).Value - 1.0)
            <= 8.0 * Real'Epsilon,
            "CDF reflection");
      end loop;
      Check
        (abs (E.Ln_Normal_Cdf (0.0).Value + Math.Log (2.0))
         <= 8.0 * Real'Epsilon,
         "log CDF zero");
   end Run;
   procedure Run64 is new Run (Long_Float);
   procedure Run32 is new Run (Float);
begin
   Run64 ("tests/fixtures/values.tsv", False);
   Run32 ("tests/fixtures/values_f32.tsv", False);
   Run64 ("tests/data/erfi_normal.tsv", True);
   Run32 ("tests/data/erfi_normal_f32.tsv", True);
end Erfcx_Tests;
