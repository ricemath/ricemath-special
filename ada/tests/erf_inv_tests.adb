with AUnit.Assertions;
with Ada.Strings.Unbounded;
with Fixture_Reader;
with Ricemath_Special.Erfcx;
with Ricemath_Special.Erf_Inv;

procedure Erf_Inv_Tests with SPARK_Mode => Off is
   --  Float arithmetic is tested, not proved.
   use Ricemath_Special;

   generic
      type Real is digits <>;
   procedure Run (Values_Path, Data_Path : String);

   procedure Run (Values_Path, Data_Path : String) is
      package Ex is new Ricemath_Special.Erfcx (Real);
      package Ei is new Ricemath_Special.Erf_Inv (Real, Ex);
      Unit   : constant Long_Float := Long_Float (Real'Epsilon);
      Values : constant Fixture_Reader.Read_Result :=
        Fixture_Reader.Read (Values_Path);
      Data   : constant Fixture_Reader.Read_Result :=
        Fixture_Reader.Read (Data_Path);
      type Inputs is array (Positive range <>) of Real;

      procedure Check (Good : Boolean; Why : String) is
      begin
         AUnit.Assertions.Assert (Good, Data_Path & ": " & Why);
      end Check;

      function Outcome (Got : Ei.R.Result) return Fixture_Reader.Outcome is
      begin
         if not Got.Ok then
            Check
              (Got.Failure.Kind = No_Value
               or else (Got.Failure.Kind = Invalid_Input
                        and then To_String (Got.Failure.Name)
                                 in "p" | "q" | "ln_p"),
               "error kind and input name");
         end if;
         return
           (Ok    => Got.Ok,
            Value => (if Got.Ok then Long_Float (Got.Value) else 0.0));
      end Outcome;

      function Erf_Inv (A : Fixture_Reader.Args) return Fixture_Reader.Outcome
      is (Outcome (Ei.Erf_Inv (Real (A (1)))));

      function Erfc_Inv (A : Fixture_Reader.Args) return Fixture_Reader.Outcome
      is (Outcome (Ei.Erfc_Inv (Real (A (1)))));

      function Nq (A : Fixture_Reader.Args) return Fixture_Reader.Outcome
      is (Outcome (Ei.Normal_Quantile (Real (A (1)))));

      function Nqu (A : Fixture_Reader.Args) return Fixture_Reader.Outcome
      is (Outcome (Ei.Normal_Quantile_Upper (Real (A (1)))));

      function Lnq (A : Fixture_Reader.Args) return Fixture_Reader.Outcome
      is (Outcome (Ei.Ln_Normal_Quantile (Real (A (1)))));

      procedure Replay
        (T : Fixture_Reader.Table; Name : String;
         F : Fixture_Reader.Fixture_Function)
      is
         Rep : constant Fixture_Reader.Report :=
           Fixture_Reader.Replay (T, Name, F, Unit);
      begin
         Check (Rep.Rows > 0, Name & " rows found");
         Check
           (Rep.Failures = 0,
            Name & ": "
            & Ada.Strings.Unbounded.To_String (Rep.First_Failure));
      end Replay;
   begin
      --  Given the fixture rows of erf_inv, erfc_inv, normal_quantile,
      --  normal_quantile_upper and ln_normal_quantile, when replayed, then
      --  every value is within its tolerance and every error row has its
      --  error kind and input name.
      --  Scenario: Run, erf_inv_tests.
      Check (Values.Ok and then Data.Ok, "fixtures read");
      Replay (Values.Data, "erf_inv", Erf_Inv'Unrestricted_Access);
      Replay (Values.Data, "erfc_inv", Erfc_Inv'Unrestricted_Access);
      Replay (Data.Data, "normal_quantile", Nq'Unrestricted_Access);
      Replay (Data.Data, "normal_quantile_upper", Nqu'Unrestricted_Access);
      Replay (Data.Data, "ln_normal_quantile", Lnq'Unrestricted_Access);

      --  Given an invalid input, then the error names the input.
      Check
        (To_String (Ei.Normal_Quantile (1.5).Failure.Name) = "p"
         and then To_String (Ei.Normal_Quantile_Upper (-0.5).Failure.Name)
                  = "q"
         and then To_String (Ei.Ln_Normal_Quantile (0.5).Failure.Name)
                  = "ln_p"
         and then To_String (Ei.Erf_Inv (2.0).Failure.Name) = "p"
         and then To_String (Ei.Erfc_Inv (-1.0).Failure.Name) = "q",
         "input names");

      --  Given the ends of each domain, then the value is exact or No_Value.
      Check
        (Ei.Erf_Inv (0.0).Value = 0.0 and then Ei.Erfc_Inv (1.0).Value = 0.0
         and then Ei.Normal_Quantile (0.5).Value = 0.0
         and then Ei.Erf_Inv (1.0).Failure.Kind = No_Value
         and then Ei.Erfc_Inv (0.0).Failure.Kind = No_Value
         and then Ei.Normal_Quantile (0.0).Failure.Kind = No_Value
         and then Ei.Ln_Normal_Quantile (0.0).Failure.Kind = No_Value,
         "endpoints");

      --  Given a probability, then the inverse undoes the forward function.
      for P of Inputs'[0.01, 0.2, 0.5, 0.9, 0.999] loop
         declare
            Root : constant Ei.R.Result := Ei.Erf_Inv (P);
         begin
            Check
              (Root.Ok
               and then abs (Ex.E.Erf (Root.Value).Value - P)
                        <= 64.0 * Real'Epsilon,
               "erf round trip");
            Check
              (Ei.Erf_Inv (-P).Value = -Root.Value, "erf_inv odd");
         end;
      end loop;
   end Run;

   procedure Run64 is new Run (Long_Float);
   procedure Run32 is new Run (Float);
begin
   Run64 ("tests/fixtures/values.tsv", "tests/data/normal_quantile.tsv");
   Run32
     ("tests/fixtures/values_f32.tsv", "tests/data/normal_quantile_f32.tsv");
end Erf_Inv_Tests;
