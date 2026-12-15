with AUnit.Assertions;
with Ada.Numerics.Generic_Elementary_Functions;
with Ada.Strings.Unbounded;
with Fixture_Reader;
with Ricemath_Special.Gamma;
with Ricemath_Special.Polygamma;

procedure Polygamma_Tests with SPARK_Mode => Off is
   --  Float arithmetic is tested, not proved.
   use Ricemath_Special;

   generic
      type Real is digits <>;
   procedure Run (Path : String; Digamma_Rows, Trigamma_Rows : Natural);

   procedure Run (Path : String; Digamma_Rows, Trigamma_Rows : Natural) is
      package G is new Ricemath_Special.Gamma (Real);
      package P is new Ricemath_Special.Polygamma (G);
      package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
      Eps  : constant Real := Real'Epsilon;
      Unit : constant Long_Float := Long_Float (Eps);
      Pi   : constant Real := 3.141_592_653_589_793;
      type Inputs is array (Positive range <>) of Real;
      Data : constant Fixture_Reader.Read_Result := Fixture_Reader.Read (Path);

      procedure Check (Good : Boolean; Why : String) is
      begin
         AUnit.Assertions.Assert (Good, Path & ": " & Why);
      end Check;

      function Close (A, B : Real; K : Real) return Boolean
      is (abs (A - B) <= K * Eps * abs B);

      function Outcome (Got : P.R.Result) return Fixture_Reader.Outcome is
      begin
         if not Got.Ok then
            Check (Got.Failure.Kind = No_Value
                   or else (Got.Failure.Kind = Invalid_Input
                            and then To_String (Got.Failure.Name) = "x"),
                   "error kind and input name");
         end if;
         return
           (Ok    => Got.Ok,
            Value => (if Got.Ok then Long_Float (Got.Value) else 0.0));
      end Outcome;

      function Dg (A : Fixture_Reader.Args) return Fixture_Reader.Outcome
      is (Outcome (P.Digamma (Real (A (1)))));

      function Tg (A : Fixture_Reader.Args) return Fixture_Reader.Outcome
      is (Outcome (P.Trigamma (Real (A (1)))));

      procedure Replay
        (Name : String; F : Fixture_Reader.Fixture_Function; Rows : Natural)
      is
         Rep : constant Fixture_Reader.Report :=
           Fixture_Reader.Replay (Data.Data, Name, F, Unit);
      begin
         Check (Rep.Rows = Rows, Name & " row count");
         Check (Rep.Failures = 0,
                Name & ": "
                & Ada.Strings.Unbounded.To_String (Rep.First_Failure));
      end Replay;

      Xs : constant Inputs := [0.3, 1.7, 9.5, 10.5, 33.0, -2.6];
   begin
      --  Given the fixture rows of digamma and trigamma, when replayed,
      --  then every value is within its tolerance and every error row has
      --  its error kind and input name.
      --  Scenario: Run, polygamma_tests.
      Check (Data.Ok, "fixture read");
      Replay ("digamma", Dg'Unrestricted_Access, Digamma_Rows);
      Replay ("trigamma", Tg'Unrestricted_Access, Trigamma_Rows);

      --  Given the Rust tests of polygamma, then the recurrences, the
      --  values at one, the reflection and the input checks hold.
      for X of Xs loop
         Check (Close (P.Digamma (X + 1.0).Value,
                       P.Digamma (X).Value + 1.0 / X, 64.0),
                "digamma recurrence");
         Check (Close (P.Trigamma (X + 1.0).Value,
                       P.Trigamma (X).Value - 1.0 / (X * X), 64.0),
                "trigamma recurrence");
      end loop;
      Check (Close (P.Digamma (1.0).Value, -0.577_215_664_901_532_9, 16.0)
             and then Close (P.Trigamma (1.0).Value, Pi * Pi / 6.0, 16.0),
             "values at one");
      for X of Inputs'[0.1, 0.3, 0.7, 0.25] loop
         Check (Close (P.Digamma (1.0 - X).Value - P.Digamma (X).Value,
                       Pi * G.Cos_Pi (X) / G.Sin_Pi (X), 256.0),
                "digamma reflection");
      end loop;
      for X of Inputs'[0.0, -1.0, -2.0, -1.0e20] loop
         Check (P.Digamma (X).Failure.Kind = No_Value
                and then P.Trigamma (X).Failure.Kind = No_Value, "poles");
      end loop;

      --  Given the other functions, then their identities hold.
      Check (Close (P.Polygamma (2, 1.0).Value, -2.404_113_806_319_188_5,
                    64.0), "polygamma at one");
      Check (To_String (P.Polygamma (65, 1.0).Failure.Name) = "n",
             "order checked first");
      Check (To_String (P.Polygamma (2, -0.5).Failure.Name) = "x",
             "negative x");
      for X of Inputs'[0.5, 3.0, 12.5] loop
         Check (Close (P.Polygamma (2, X).Value,
                       P.Polygamma (2, X + 1.0).Value
                       - 2.0 / (X * X * X), 256.0), "polygamma recurrence");
         Check (Close (P.Polygamma (2, X).Value,
                       -2.0 * P.Hurwitz_Zeta (3.0, X).Value, 256.0),
                "polygamma and Hurwitz zeta");
      end loop;
      Check (Close (P.Zeta (2.0).Value, Pi * Pi / 6.0, 64.0)
             and then Close (P.Zeta (-1.0).Value, -1.0 / 12.0, 64.0)
             and then P.Zeta (-2.0).Value = 0.0
             and then P.Zeta (1.0).Failure.Kind = No_Value
             and then P.Zetac (100.0).Value > 0.0
             and then P.Zeta (-1.0e-30).Value = -0.5,
             "zeta values");
      Check (Close (P.Dilog (1.0).Value, Pi * Pi / 6.0, 64.0)
             and then Close (P.Dilog (-1.0).Value, -Pi * Pi / 12.0, 64.0)
             and then not P.Dilog (1.5).Ok
             and then P.Dirichlet_Eta (-2.0).Value = 0.0
             and then P.Dirichlet_Eta (0.0).Value = 0.5,
             "dilog and eta values");
      for X of Inputs'[0.25, 0.5, 0.75] loop
         Check (Close (P.Dilog (X).Value + P.Dilog (1.0 - X).Value,
                       Pi * Pi / 6.0 - Math.Log (X) * G.Ln_1p (-X), 64.0),
                "dilog reflection");
      end loop;
   end Run;

   procedure Run64 is new Run (Long_Float);
   procedure Run32 is new Run (Float);
begin
   Run64 ("tests/fixtures/values.tsv", 81, 83);
   Run32 ("tests/fixtures/values_f32.tsv", 73, 75);
end Polygamma_Tests;
