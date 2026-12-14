with Ada.Command_Line;
with Ada.Text_IO;
with AUnit;
with AUnit.Assertions;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Cases;
with AUnit.Test_Suites;
with Ricemath_Special;

--  The tests and the runner share this one unit, to keep the file count low.
procedure Test_Runner is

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

   overriding procedure Register_Tests (T : in out Test) is
   begin
      Register_Routine
        (T, Check_Version'Unrestricted_Access, "Version equals Cargo.toml");
      Register_Routine
        (T, Check_Texts'Unrestricted_Access, "error texts equal Rust");
      Register_Routine
        (T, Check_Float'Unrestricted_Access, "Float result");
      Register_Routine
        (T, Check_Long_Float'Unrestricted_Access, "Long_Float result");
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
