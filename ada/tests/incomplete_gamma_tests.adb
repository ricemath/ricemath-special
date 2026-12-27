with AUnit.Assertions;
with Ada.Strings.Unbounded;
with Fixture_Reader;
with Ricemath_Special.Gamma;
with Ricemath_Special.Incomplete_Gamma;

procedure Incomplete_Gamma_Tests with SPARK_Mode => Off is
   --  Float arithmetic is tested, not proved.
   use Ricemath_Special;

   generic
      type Real is digits <>;
   procedure Run (Path : String);

   procedure Run (Path : String) is
      package G is new Ricemath_Special.Gamma (Real);
      package Ig is new Ricemath_Special.Incomplete_Gamma (G);
      Unit : constant Long_Float := Long_Float (Real'Epsilon);
      type Inputs is array (Positive range <>) of Real;
      Data : constant Fixture_Reader.Read_Result := Fixture_Reader.Read (Path);

      procedure Check (Good : Boolean; Why : String) is
      begin
         AUnit.Assertions.Assert (Good, Path & ": " & Why);
      end Check;

      function Outcome
        (Got : G.R.Result) return Fixture_Reader.Outcome is
      begin
         if not Got.Ok then
            Check
              (Got.Failure.Kind = Invalid_Input
               and then To_String (Got.Failure.Name) in "a" | "x",
               "error kind and input name");
         end if;
         return
           (Ok    => Got.Ok,
            Value => (if Got.Ok then Long_Float (Got.Value) else 0.0));
      end Outcome;

      function P (A : Fixture_Reader.Args) return Fixture_Reader.Outcome
      is (Outcome (Ig.Gamma_P (Real (A (1)), Real (A (2)))));

      function Q (A : Fixture_Reader.Args) return Fixture_Reader.Outcome
      is (Outcome (Ig.Gamma_Q (Real (A (1)), Real (A (2)))));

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
      --  Given the fixture rows of gamma_p and gamma_q, when replayed, then
      --  every value is within k * eps * scale and every error row has its
      --  error kind and input name. Scenario: Run, incomplete_gamma_tests.
      Check (Data.Ok, "fixture read");
      Replay ("gamma_p", P'Unrestricted_Access);
      Replay ("gamma_q", Q'Unrestricted_Access);

      --  Given the Rust tests of incomplete_gamma, then the tails sum to one
      --  and the zero and domain rules hold.
      for A of Inputs'[0.001, 0.5, 2.5, 30.0] loop
         for X of Inputs'[0.1, 1.0, 3.0, 50.0] loop
            declare
               T : constant Ig.Tails := Ig.Gamma_Pq (A, X);
            begin
               Check
                 (T.Ok
                  and then abs (T.P + T.Q - 1.0) <= 32.0 * Real'Epsilon,
                  "tails sum to one");
            end;
         end loop;
      end loop;
      Check (Ig.Gamma_P (2.0, 0.0).Value = 0.0
             and then Ig.Gamma_Q (2.0, 0.0).Value = 1.0, "zero argument");
      Check (Ig.Gamma_P (0.0, 1.0).Failure.Kind = Invalid_Input
             and then To_String (Ig.Gamma_P (0.0, 1.0).Failure.Name) = "a"
             and then To_String (Ig.Gamma_P (1.0, -1.0).Failure.Name) = "x"
             and then To_String
                        (Ig.Gamma_P (1.0, Real'Copy_Sign (0.0, -1.0))
                           .Failure.Name) = "x",
             "input checks in signature order");
      Check (abs (Ig.Gamma_P (1.0, 1.0).Value - (1.0 - 0.36787944117144233))
             <= 64.0 * Real'Epsilon, "a = 1 is the exponential tail");
      Check (abs (Ig.Gamma_P (1.0, 1.0e-5).Value + Ig.Exp_M1 (-1.0e-5))
             <= 64.0 * Real'Epsilon * 1.0e-5, "exp_m1 route");

      --  Given the exponential integrals, then the identities of E_n hold.
      Check (Ig.Expint_En (3, 0.0).Value = 0.5
             and then not Ig.Expint_En (1, 0.0).Ok
             and then not Ig.Expint_En (1001, 1.0).Ok
             and then Ig.Expint_E1 (2.0).Value = Ig.Expint_En (1, 2.0).Value,
             "expint domain");
      for X of Inputs'[0.3, 1.0, 2.5] loop
         declare
            E1 : constant Real := Ig.Expint_En (1, X).Value;
            E2 : constant Real := Ig.Expint_En (2, X).Value;
            Ex : constant Real := 1.0 + Ig.Exp_M1 (-X);
         begin
            Check (abs (E2 - (Ex - X * E1)) <= 256.0 * Real'Epsilon,
                   "E_2 recurrence");
         end;
      end loop;
   end Run;

   procedure Run64 is new Run (Long_Float);
   procedure Run32 is new Run (Float);
begin
   Run64 ("tests/fixtures/values.tsv");
   Run32 ("tests/fixtures/values_f32.tsv");
end Incomplete_Gamma_Tests;
