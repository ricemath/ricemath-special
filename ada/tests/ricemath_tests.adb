with Ada.Text_IO;
with AUnit.Assertions;
with Ricemath_Special;

package body Ricemath_Tests is

   use AUnit.Test_Cases.Registration;
   use Ricemath_Special;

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
      Register_Routine (T, Check_Version'Access, "Version equals Cargo.toml");
      Register_Routine (T, Check_Texts'Access, "error texts equal Rust");
      Register_Routine (T, Check_Float'Access, "Float result");
      Register_Routine (T, Check_Long_Float'Access, "Long_Float result");
   end Register_Tests;

   overriding function Name (T : Test) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Ricemath_Special");
   end Name;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test (new Test);
      return Result;
   end Suite;

end Ricemath_Tests;
