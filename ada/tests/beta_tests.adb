with AUnit.Assertions;
with Ada.Strings.Unbounded;
with Fixture_Reader;
with Ricemath_Special.Beta_Inc_Inv;
with Ricemath_Special.Gamma;
with Ricemath_Special.Incomplete_Beta;

procedure Beta_Tests with SPARK_Mode => Off is
   --  Float arithmetic is tested, not proved.
   use Ricemath_Special;
   use Fixture_Reader;
   use Ada.Strings.Unbounded;

   generic
      type Real is digits <>;
   procedure Run (Path : String);

   procedure Run (Path : String) is
      package G is new Ricemath_Special.Gamma (Real);
      package Ib is new Ricemath_Special.Incomplete_Beta (G);
      package Inv is new Ricemath_Special.Beta_Inc_Inv (G, Ib);
      Data  : constant Read_Result := Read (Path);
      Count : Natural := 0;
      type Inputs is array (Positive range <>) of Real;

      procedure Check (Good : Boolean; Why : String) is
      begin
         AUnit.Assertions.Assert (Good, Path & ": " & Why);
      end Check;
   begin
      --  Given the fixture rows of beta_inc and beta_inc_inv, when
      --  replayed, then every value is within k * eps * scale and every
      --  error row has the error kind and input name.
      --  Scenario: Run in beta_tests.adb.
      Check (Data.Ok, "fixture read");
      for Row of Data.Data.Rows loop
         declare
            Name : constant String :=
              To_String (Row (Col (Data.Data, "function")));
         begin
            if Name in "beta_inc" | "beta_inc_inv" then
               Count := Count + 1;
               declare
                  function Field (Key : String) return String
                  is (To_String (Row (Col (Data.Data, Key))));
                  function N (Key : String) return Long_Float
                  is (Num (Field (Key)));
                  A   : constant Real := Real (Num (To_String (Row (2))));
                  B   : constant Real := Real (Num (To_String (Row (3))));
                  X   : constant Real := Real (Num (To_String (Row (4))));
                  Got : constant G.R.Result :=
                    (if Name = "beta_inc"
                     then Ib.Beta_Inc (A, B, X)
                     else Inv.Beta_Inc_Inv (A, B, X));
                  Err : constant String := Field ("error");
               begin
                  if Err /= "-" then
                     Check
                       (not Got.Ok
                        and then Got.Failure.Kind = Invalid_Input
                        and then "InvalidInput:" & To_String (Got.Failure.Name)
                                 = Err,
                        Name & " expected " & Err);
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

      --  Given the Rust tests of beta_inc_inv, then exact roots keep bits.
      declare
         P   : constant Real := 1.0 - Real'Epsilon;
         Sol : constant Inv.Solved := Inv.Solve (1.0, 1.0, P);
      begin
         Check
           (Sol.Ok and then Sol.X = P and then Sol.Y = Real'Epsilon,
            "uniform upper boundary");
      end;
      for K of Inputs'[1.0, 5.0, 9.0, 13.0, 20.0, 27.0, 31.0] loop
         for Reflected in Boolean loop
            declare
               P    : constant Real := K / 32.0;
               Want : constant Real := (if Reflected then 1.0 - P else P);
               Got  : constant G.R.Result :=
                 Inv.Solve_Coordinate (1.0, 1.0, P, Reflected);
            begin
               Check (Got.Ok and then Got.Value = Want, "uniform bits");
            end;
         end loop;
         declare
            X   : constant Real := K / 32.0;
            Got : constant G.R.Result :=
              Inv.Solve_Coordinate (2.0, 1.0, 1.0 - X * X, True);
         begin
            Check (Got.Ok and then Got.Value = X, "reflected polynomial");
         end;
      end loop;
      --  Given the Rust tests of incomplete_beta, then the coordinates and
      --  endpoints hold.
      declare
         K : constant Ib.Coordinate := Ib.F_Coordinate (2.0, 2.0, 2.0);
         T : constant Real := Real'Succ (0.0);
         U : constant Ib.Coordinate := Ib.F_Coordinate (T, T, 0.25);
      begin
         Check
           (K.Ok
            and then K.Swap
            and then K.A = 1.0
            and then K.B = 1.0
            and then abs (K.Z - 1.0 / 3.0) <= Real'Epsilon,
            "swap boundary");
         Check
           (U.Ok and then not U.Swap and then abs (U.Z - 0.2) < 1.0e-5,
            "intermediate underflow");
      end;
      Check
        (Ib.Beta_Inc (2.0, 3.0, 0.0).Value = 0.0
         and then Ib.Beta_Inc (2.0, 3.0, 1.0).Value = 1.0
         and then Ib.Beta_Inc_C (2.0, 3.0, 0.0).Value = 1.0
         and then Ib.Beta_Inc_C (2.0, 3.0, 1.0).Value = 0.0,
         "endpoints");
      Check
        (Ib.Student_T_Cdf (2.0, 0.0).Value = 0.5
         and then Ib.F_Cdf (2.0, 3.0, 0.0).Value = 0.0
         and then Ib.F_Sf (2.0, 3.0, 0.0).Value = 1.0
         and then Ib.Binomial_Cdf (10.0, 10.0, 0.5).Value = 1.0
         and then not Ib.Binomial_Cdf (1.5, 10.0, 0.5).Ok,
         "distribution documents");
   end Run;

   procedure Run64 is new Run (Long_Float);
   procedure Run32 is new Run (Float);
begin
   Run64 ("tests/fixtures/values.tsv");
   Run32 ("tests/fixtures/values_f32.tsv");
end Beta_Tests;
