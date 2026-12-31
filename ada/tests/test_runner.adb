with Ada.Command_Line;
with Ada.Text_IO;
with AUnit;
with AUnit.Assertions;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Cases;
with AUnit.Test_Suites;
with Ricemath_Special;
with Ricemath_Special.Erf;
with Erfcx_Tests;
with Stable_Tests;
with Struve_Tests;
with Fresnel_Trig_Tests;
with Zeta_Complex_Tests;
with Airy_Tests;
with Bessel_Tests;
with Bessel_Real_Tests;
with Gamma_Tests;
with Beta_Tests;
with Incomplete_Gamma_Tests;
with Gamma_Inv_Tests;
with Distributions_Tests;
with Erf_Inv_Tests;
with Polygamma_Tests;
with Uncertain_Tests;
with Language_Gaps_Tests;
with Fixture_Reader;
with Ada.Strings.Unbounded;

--  The tests and the runner share this one unit, to keep the file count low.
procedure Test_Runner
  with SPARK_Mode => Off
  --  Float arithmetic and math properties are tested, not proved.
is

   use AUnit.Test_Cases.Registration;
   use Ricemath_Special;

   type Test is new AUnit.Test_Cases.Test_Case with null record;

   overriding procedure Register_Tests (T : in out Test);

   overriding function Name (T : Test) return AUnit.Message_String;

   Cargo_Path : constant String := "Cargo.toml";

   function Cargo_Version return String is
      File   : Ada.Text_IO.File_Type;
      Prefix : constant String := "version = """;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Cargo_Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line'Length > Prefix'Length
              and then Line (Line'First .. Line'First + Prefix'Length - 1)
                = Prefix
            then
               Ada.Text_IO.Close (File);
               return Line (Line'First + Prefix'Length .. Line'Last - 1);
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      return "";
   end Cargo_Version;

   procedure Check_Version (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      AUnit.Assertions.Assert
        (Version = Cargo_Version, "Version differs from Cargo.toml");
   end Check_Version;

   procedure Check_Texts (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      AUnit.Assertions.Assert
        (Display (Invalid_Input_Error ("x", "r")) = "invalid input x: r",
         "invalid input text");
      AUnit.Assertions.Assert
        (Display (No_Value_Error ("r")) = "no value: r", "no value text");
      AUnit.Assertions.Assert
        (Display (No_Convergence_Error ("r")) = "no convergence: r",
         "no convergence text");
      AUnit.Assertions.Assert
        (Display (No_Value_Error ("the argument is a pole of the function"))
         = "no value: the argument is a pole of the function",
         "pole text");
   end Check_Texts;

   procedure Check_Float (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      use Ricemath_Special.Float_Results;
      Good : constant Result := Success (2.5);
      Bad  : constant Result := Fail (No_Value_Error ("r"));
   begin
      AUnit.Assertions.Assert (Good.Ok and then Good.Value = 2.5, "ok value");
      AUnit.Assertions.Assert
        (not Bad.Ok and then Display (Bad.Failure) = "no value: r",
         "error value");
   end Check_Float;

   procedure Check_Long_Float
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      use Ricemath_Special.Long_Float_Results;
      Good : constant Result := Success (2.5);
      Bad  : constant Result := Fail (No_Convergence_Error ("r"));
   begin
      AUnit.Assertions.Assert (Good.Ok and then Good.Value = 2.5, "ok value");
      AUnit.Assertions.Assert
        (not Bad.Ok and then Display (Bad.Failure) = "no convergence: r",
         "error value");
   end Check_Long_Float;

   function Fixture_Path (Name : String) return String
   is ("tests/fixtures/" & Name);

   procedure Check_Row_Counts (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      use Fixture_Reader;
      F64 : constant Read_Result := Read (Fixture_Path ("values.tsv"));
      F32 : constant Read_Result := Read (Fixture_Path ("values_f32.tsv"));
   begin
      AUnit.Assertions.Assert (F64.Ok and then F32.Ok, "fixture files read");
      --  The row counts of the Go reader (go/internal/fixture), as the file
      --  headers state them.
      AUnit.Assertions.Assert
        (Natural (F64.Data.Rows.Length) = 4057, "values.tsv rows");
      AUnit.Assertions.Assert
        (Natural (F32.Data.Rows.Length) = 3139, "values_f32.tsv rows");
      AUnit.Assertions.Assert
        (Col (F64.Data, "scale") > 0 and then Col (F64.Data, "zzz") = 0,
         "column index");
   end Check_Row_Counts;

   procedure Check_Bad_Row (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      use Fixture_Reader;
      File : Ada.Text_IO.File_Type;
      Path : constant String := "target/ada/bad_fixture.tsv";
   begin
      Ada.Text_IO.Create (File, Ada.Text_IO.Out_File, Path);
      Ada.Text_IO.Put_Line (File, "# comment");
      Ada.Text_IO.Put_Line (File, "a" & ASCII.HT & "b");
      Ada.Text_IO.Put_Line (File, "1" & ASCII.HT & "2");
      Ada.Text_IO.Put_Line (File, "3");
      Ada.Text_IO.Close (File);
      declare
         R : constant Read_Result := Read (Path);
      begin
         AUnit.Assertions.Assert (not R.Ok, "bad row is an error");
         AUnit.Assertions.Assert
           (R.Line = 4, "the error names line 4");
         AUnit.Assertions.Assert
           (Ada.Strings.Unbounded.Index
              (R.Message, "line 4") > 0, "the text names line 4");
      end;
   end Check_Bad_Row;

   procedure Check_Numbers (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      use Fixture_Reader;
   begin
      AUnit.Assertions.Assert (Num ("1e-05") = 1.0e-05, "exponent only");
      AUnit.Assertions.Assert (Num ("0.25") = 0.25, "decimal");
      AUnit.Assertions.Assert (Num ("nan") /= Num ("nan"), "nan");
      AUnit.Assertions.Assert (Num ("inf") > Long_Float'Last, "inf");
      AUnit.Assertions.Assert (Num ("-inf") < -Long_Float'Last, "-inf");
   end Check_Numbers;

   function Never (A : Fixture_Reader.Args) return Fixture_Reader.Outcome is
      pragma Unreferenced (A);
   begin
      return (Ok => False, Value => 0.0);
   end Never;

   procedure Check_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      use Fixture_Reader;
      F64 : constant Read_Result := Read (Fixture_Path ("values.tsv"));
      R   : constant Report :=
        Replay (F64.Data, "gamma", Never'Unrestricted_Access);
   begin
      AUnit.Assertions.Assert (R.Rows > 0, "gamma rows found");
      AUnit.Assertions.Assert
        (R.Failures = R.Rows - R.Error_Rows,
         "a function that always fails is rejected on every value row");
   end Check_Replay;

   package E64 is new Ricemath_Special.Erf (Long_Float);
   package E32 is new Ricemath_Special.Erf (Float);

   function Erf64 (A : Fixture_Reader.Args) return Fixture_Reader.Outcome is
      R : constant E64.R.Result := E64.Erf (A (A'First));
   begin
      if not R.Ok then
         AUnit.Assertions.Assert
           (R.Failure.Kind = Invalid_Input and then
            To_String (R.Failure.Name) = "x" and then
            To_String (R.Failure.Reason) = "must be finite",
            "fixture error kind, input name and reason");
      end if;
      return (Ok => R.Ok, Value => (if R.Ok then R.Value else 0.0));
   end Erf64;

   function Erfc64 (A : Fixture_Reader.Args) return Fixture_Reader.Outcome is
      R : constant E64.R.Result := E64.Erfc (A (A'First));
   begin
      if not R.Ok then
         AUnit.Assertions.Assert
           (R.Failure.Kind = Invalid_Input and then
            To_String (R.Failure.Name) = "x" and then
            To_String (R.Failure.Reason) = "must be finite",
            "fixture error kind, input name and reason");
      end if;
      return (Ok => R.Ok, Value => (if R.Ok then R.Value else 0.0));
   end Erfc64;

   function Erf32 (A : Fixture_Reader.Args) return Fixture_Reader.Outcome is
      R : constant E32.R.Result := E32.Erf (Float (A (A'First)));
   begin
      if not R.Ok then
         AUnit.Assertions.Assert
           (R.Failure.Kind = Invalid_Input and then
            To_String (R.Failure.Name) = "x" and then
            To_String (R.Failure.Reason) = "must be finite",
            "fixture error kind, input name and reason");
      end if;
      return
        (Ok => R.Ok, Value => (if R.Ok then Long_Float (R.Value) else 0.0));
   end Erf32;

   function Erfc32 (A : Fixture_Reader.Args) return Fixture_Reader.Outcome is
      R : constant E32.R.Result := E32.Erfc (Float (A (A'First)));
   begin
      if not R.Ok then
         AUnit.Assertions.Assert
           (R.Failure.Kind = Invalid_Input and then
            To_String (R.Failure.Name) = "x" and then
            To_String (R.Failure.Reason) = "must be finite",
            "fixture error kind, input name and reason");
      end if;
      return
        (Ok => R.Ok, Value => (if R.Ok then Long_Float (R.Value) else 0.0));
   end Erfc32;

   procedure Replay_One
     (Table : Fixture_Reader.Table; Name : String;
      F     : Fixture_Reader.Fixture_Function; Unit : Long_Float;
      Rows, Errors : Natural)
   is
      R : constant Fixture_Reader.Report :=
        Fixture_Reader.Replay (Table, Name, F, Unit);
   begin
      AUnit.Assertions.Assert
        (R.Failures = 0,
         Name & " replay: "
         & Ada.Strings.Unbounded.To_String (R.First_Failure));
      AUnit.Assertions.Assert
        (R.Rows = Rows and then R.Error_Rows = Errors,
         Name & " row counts" & R.Rows'Image & R.Error_Rows'Image);
   end Replay_One;

   procedure Check_Erf_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      F64 : constant Fixture_Reader.Read_Result :=
        Fixture_Reader.Read (Fixture_Path ("values.tsv"));
      F32 : constant Fixture_Reader.Read_Result :=
        Fixture_Reader.Read (Fixture_Path ("values_f32.tsv"));
   begin
      Replay_One (F64.Data, "erf", Erf64'Unrestricted_Access, 2.0 ** (-52),
                  74, 3);
      Replay_One (F64.Data, "erfc", Erfc64'Unrestricted_Access, 2.0 ** (-52),
                  67, 3);
      Replay_One (F32.Data, "erf", Erf32'Unrestricted_Access, 2.0 ** (-23),
                  68, 3);
      Replay_One (F32.Data, "erfc", Erfc32'Unrestricted_Access, 2.0 ** (-23),
                  58, 3);
   end Check_Erf_Replay;

   generic
      type Real is digits <>;
   procedure Erf_Properties;

   --  Given either precision, when erf runs, then Rust identities and
   --  limits hold. Scenario: Erf_Properties, ada/tests/test_runner.adb.
   procedure Erf_Properties is
      package E is new Ricemath_Special.Erf (Real);
      Eps : constant Real := Real'Model_Epsilon;
      Factor : constant Real := E.Series (Eps) / Eps;
      type Inputs is array (Positive range <>) of Real;

      procedure Check (Condition : Boolean; Message : String) is
      begin
         AUnit.Assertions.Assert (Condition, Real'Digits'Image & Message);
      end Check;
   begin
      Check (E.Erf (0.0).Value = 0.0 and E.Erfc (0.0).Value = 1.0,
             " zero values");
      for X of Inputs'[1.0e-10, 0.3, 1.0, 2.5, 5.0] loop
         Check (E.Erf (-X).Value = -E.Erf (X).Value, " erf odd");
         Check (abs (E.Erfc (-X).Value - (2.0 - E.Erfc (X).Value))
                <= 32.0 * Eps, " erfc reflection");
      end loop;
      for X of Inputs'[-3.0, -0.5, 0.0, 0.5, 1.0, 1.5, 3.0] loop
         Check (abs (E.Erf (X).Value + E.Erfc (X).Value - 1.0)
                <= 32.0 * Eps, " erf + erfc");
      end loop;
      Check (E.Series (0.0) = 0.0, " series at zero");
      for X of Inputs'[1.0e-8, 0.2, 0.5, 1.0] loop
         Check (E.Series (-X) = -E.Series (X), " series odd");
      end loop;
      Check (E.Series (1.0) > 0.0 and E.Series (1.0) < Factor,
             " series at one");
      Check (E.Cfx (1.0).Value > 0.0 and
             E.Cfx (1.0).Value < Factor * 0.5, " cfx at one");
      Check (abs (Factor * 0.5 / 6.0 - E.Cfx (6.0).Value)
             <= (Factor * 0.5 / 6.0) / 36.0, " cfx asymptotic");
      Check (E.Cfx (5.0).Value > 0.0 and
             E.Cfx (5.0).Value < Factor * 0.5 / 5.0, " cfx at five");
      Check (E.Erfc (30.0).Value = 0.0, " erfc underflow");
      for X of Inputs'[Real'Last, -Real'Last] loop
         Check (E.Erf (X).Value = Real'Copy_Sign (1.0, X), " erf limit");
         Check (E.Erfc (X).Value = (if X > 0.0 then 0.0 else 2.0),
                " erfc limit");
      end loop;
   end Erf_Properties;

   procedure Properties64 is new Erf_Properties (Long_Float);
   procedure Properties32 is new Erf_Properties (Float);

   procedure Check_Erf_Rust_Tests
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
   begin
      Properties64;
      Properties32;
   end Check_Erf_Rust_Tests;

   procedure Check_Erfcx (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Erfcx_Tests;
   end Check_Erfcx;

   procedure Check_Stable (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Stable_Tests;
   end Check_Stable;

   procedure Check_Struve (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Struve_Tests;
   end Check_Struve;

   procedure Check_Fresnel_Trig (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
   begin
      Fresnel_Trig_Tests;
   end Check_Fresnel_Trig;

   procedure Check_Zeta_Complex
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
   begin
      Zeta_Complex_Tests;
   end Check_Zeta_Complex;

   procedure Check_Bessel (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Bessel_Tests;
   end Check_Bessel;

   procedure Check_Bessel_Real (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Bessel_Real_Tests;
   end Check_Bessel_Real;

   procedure Check_Airy (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Airy_Tests;
   end Check_Airy;

   procedure Check_Gamma (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Gamma_Tests;
   end Check_Gamma;

   procedure Check_Beta (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Beta_Tests;
   end Check_Beta;

   procedure Check_Incomplete_Gamma
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
   begin
      Incomplete_Gamma_Tests;
   end Check_Incomplete_Gamma;

   procedure Check_Gamma_Inv (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Gamma_Inv_Tests;
   end Check_Gamma_Inv;

   procedure Check_Distributions
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
   begin
      Distributions_Tests;
   end Check_Distributions;

   procedure Check_Erf_Inv (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Erf_Inv_Tests;
   end Check_Erf_Inv;

   procedure Check_Polygamma (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Polygamma_Tests;
   end Check_Polygamma;

   procedure Check_Uncertain
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
   begin
      Uncertain_Tests;
   end Check_Uncertain;

   procedure Check_Language_Gaps
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
   begin
      Language_Gaps_Tests;
   end Check_Language_Gaps;

   overriding procedure Register_Tests (T : in out Test) is
   begin
      Register_Routine
        (T, Check_Distributions'Unrestricted_Access,
         "distribution functions");
      Register_Routine
        (T, Check_Language_Gaps'Unrestricted_Access, "language gap replays");
      Register_Routine
        (T, Check_Uncertain'Unrestricted_Access, "uncertain calls");
      Register_Routine
        (T, Check_Erf_Inv'Unrestricted_Access,
         "inverse error functions and normal quantiles");
      Register_Routine
        (T, Check_Polygamma'Unrestricted_Access, "polygamma and zeta");
      Register_Routine
        (T, Check_Gamma_Inv'Unrestricted_Access, "incomplete gamma inverses");
      Register_Routine
        (T, Check_Incomplete_Gamma'Unrestricted_Access,
         "incomplete gamma and exponential integrals");
      Register_Routine
        (T, Check_Beta'Unrestricted_Access, "incomplete beta and inverse");
      Register_Routine
        (T, Check_Gamma'Unrestricted_Access, "gamma, beta, gamma_ratio");
      Register_Routine
        (T, Check_Stable'Unrestricted_Access, "stable helper functions");
      Register_Routine
        (T, Check_Erfcx'Unrestricted_Access, "scaled error functions");
      Register_Routine
        (T, Check_Struve'Unrestricted_Access, "Struve functions");
      Register_Routine
        (T,
         Check_Fresnel_Trig'Unrestricted_Access,
         "Fresnel, trig and Ei integrals");
      Register_Routine
        (T,
         Check_Zeta_Complex'Unrestricted_Access,
         "complex zeta and L-functions");
      Register_Routine
        (T, Check_Bessel'Unrestricted_Access, "Bessel functions");
      Register_Routine
        (T, Check_Bessel_Real'Unrestricted_Access,
         "Bessel real order and zeros");
      Register_Routine
        (T, Check_Airy'Unrestricted_Access, "Airy functions");
      Register_Routine
        (T, Check_Erf_Replay'Unrestricted_Access, "erf and erfc replay");
      Register_Routine
        (T, Check_Erf_Rust_Tests'Unrestricted_Access, "erf Rust tests");
      Register_Routine
        (T, Check_Version'Unrestricted_Access, "Version equals Cargo.toml");
      Register_Routine
        (T, Check_Texts'Unrestricted_Access, "error texts equal Rust");
      Register_Routine
        (T, Check_Float'Unrestricted_Access, "Float result");
      Register_Routine
        (T, Check_Long_Float'Unrestricted_Access, "Long_Float result");
      Register_Routine
        (T, Check_Row_Counts'Unrestricted_Access, "row counts equal Go");
      Register_Routine
        (T, Check_Bad_Row'Unrestricted_Access, "bad row names the line");
      Register_Routine
        (T, Check_Numbers'Unrestricted_Access, "number fields");
      Register_Routine
        (T, Check_Replay'Unrestricted_Access, "replay rejects wrong results");
   end Register_Tests;

   overriding function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Ricemath_Special");
   end Name;

   The_Suite : aliased AUnit.Test_Suites.Test_Suite;
   The_Test  : aliased Test;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
   begin
      The_Suite.Add_Test (The_Test'Unchecked_Access);
      return The_Suite'Unchecked_Access;
   end Suite;

   function Run is new AUnit.Run.Test_Runner_With_Status (Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
   Status   : AUnit.Status;
   use type AUnit.Status;
begin
   Status := Run (Reporter);
   if Status /= AUnit.Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Test_Runner;
