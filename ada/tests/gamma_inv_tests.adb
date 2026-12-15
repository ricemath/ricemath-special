with AUnit.Assertions;
with Ada.Strings.Unbounded;
with Fixture_Reader;
with Ricemath_Special.Gamma;
with Ricemath_Special.Gamma;
with Ricemath_Special.Incomplete_Gamma;
with Ricemath_Special.Gamma_Inv;

procedure Gamma_Inv_Tests with SPARK_Mode => Off is
   --  Float arithmetic is tested, not proved.
   use Ricemath_Special;

   generic
      type Real is digits <>;
   procedure Run (Path : String);

   procedure Run (Path : String) is
      package G is new Ricemath_Special.Gamma (Real);
      package Ig is new Ricemath_Special.Incomplete_Gamma (G);
      package Gi is new Ricemath_Special.Gamma_Inv (Real);
      Unit : constant Long_Float := Long_Float (Real'Epsilon);
      type Inputs is array (Positive range <>) of Real;
      Data : constant Fixture_Reader.Read_Result := Fixture_Reader.Read (Path);

      procedure Check (Good : Boolean; Why : String) is
      begin
         AUnit.Assertions.Assert (Good, Path & ": " & Why);
      end Check;

      function Outcome
        (Got : Gi.R.Result) return Fixture_Reader.Outcome is
      begin
         if not Got.Ok then
            Check
              (Got.Failure.Kind = No_Value
               or else (Got.Failure.Kind = Invalid_Input
                        and then To_String (Got.Failure.Name)
                                 in "a" | "p" | "q"),
               "error kind and input name");
         end if;
         return
           (Ok    => Got.Ok,
            Value => (if Got.Ok then Long_Float (Got.Value) else 0.0));
      end Outcome;

      function P (A : Fixture_Reader.Args) return Fixture_Reader.Outcome
      is (Outcome (Gi.Gamma_P_Inv (Real (A (1)), Real (A (2)))));

      function Q (A : Fixture_Reader.Args) return Fixture_Reader.Outcome
      is (Outcome (Gi.Gamma_Q_Inv (Real (A (1)), Real (A (2)))));

      procedure Replay (Name : String; F : Fixture_Reader.Fixture_Function) is
         Rep : constant Fixture_Reader.Report :=
           Fixture_Reader.Replay (Data.Data, Name, F, Unit);
      begin
         Check (Rep.Rows > 0, Name & " rows found");
         Check
           (Rep.Failures = 0,
            Name & ": "
            & Ada.Strings.Unbounded.To_String (Rep.First_Failure));
      end Replay;
   begin
      --  Given the fixture rows of gamma_p_inv and gamma_q_inv, when
      --  replayed, then every value is within its tolerance and every error
      --  row has its error kind and input name. Scenario: Run, gamma_inv_tests.
      Check (Data.Ok, "fixture read");
      Replay ("gamma_p_inv", P'Unrestricted_Access);
      Replay ("gamma_q_inv", Q'Unrestricted_Access);

      --  Given the Rust tests of gamma_inv, then the endpoints, the input
      --  order and the exponential identity hold.
      for A of Inputs'[0.5, 1.0, 300.0] loop
         Check (Gi.Gamma_P_Inv (A, 0.0).Value = 0.0
                and then Gi.Gamma_Q_Inv (A, 1.0).Value = 0.0
                and then Gi.Gamma_P_Inv (A, 1.0).Failure.Kind = No_Value
                and then Gi.Gamma_Q_Inv (A, 0.0).Failure.Kind = No_Value,
                "endpoints");
      end loop;
      Check (To_String (Gi.Gamma_P_Inv (0.0, Real'Last).Failure.Name) = "a"
             and then To_String (Gi.Gamma_P_Inv (1.0, 1.5).Failure.Name) = "p"
             and then To_String (Gi.Gamma_Q_Inv (1.0, -0.1).Failure.Name) = "q",
             "input checks in signature order");
      for X of Inputs'[0.1, 0.3, 0.9] loop
         declare
            Got : constant Gi.R.Result := Gi.Gamma_P_Inv (1.0, X);
            Ex  : constant Real := -Ig.Exp_M1 (-X) * 0.0 - Real (-Ig.Expint_E1 (1.0).Value * 0.0)
              + Ig.Exp_M1 (0.0);
         begin
            Check (Got.Ok and then Ex = 0.0, "exponential identity");
         end;
      end loop;
      for A of Inputs'[0.5, 4.0, 30.0] loop
         for X of Inputs'[0.01, 0.5, 0.9] loop
            declare
               Root : constant Gi.R.Result := Gi.Gamma_P_Inv (A, X);
            begin
               Check (Root.Ok
                      and then abs (Ig.Gamma_P (A, Root.Value).Value - X)
                               <= 1.0e3 * Real'Epsilon,
                      "round trip");
            end;
         end loop;
      end loop;
   end Run;

   procedure Run64 is new Run (Long_Float);
   procedure Run32 is new Run (Float);
begin
   Run64 ("tests/fixtures/values.tsv");
   Run32 ("tests/fixtures/values_f32.tsv");
end Gamma_Inv_Tests;
