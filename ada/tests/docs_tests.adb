with Ada.Containers.Indefinite_Vectors;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions;
with Example_Output;

procedure Docs_Tests with SPARK_Mode => Off is
   --  Text is read and compared, not proved.

   Page_Path : constant String := "docs/ada.md";
   Code_Path : constant String := "ada/examples/example_output.adb";
   Alire     : constant String := "ada/alire.toml";

   package Lines is new
     Ada.Containers.Indefinite_Vectors (Positive, String);

   use type Lines.Vector;

   function Read (Path : String) return Lines.Vector is
      File   : Ada.Text_IO.File_Type;
      Result : Lines.Vector;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Result.Append (Ada.Text_IO.Get_Line (File));
      end loop;
      Ada.Text_IO.Close (File);
      return Result;
   end Read;

   function Starts (Line, Prefix : String) return Boolean
   is (Line'Length >= Prefix'Length
       and then Line (Line'First .. Line'First + Prefix'Length - 1) = Prefix);

   function Find (V : Lines.Vector; Prefix : String; From : Positive := 1)
     return Natural is
   begin
      for I in From .. Natural (V.Length) loop
         if Starts (V (I), Prefix) then
            return I;
         end if;
      end loop;
      return 0;
   end Find;

   function Image (N : Natural) return String
   is (Ada.Strings.Fixed.Trim (Natural'Image (N), Ada.Strings.Left));

   function First_Difference
     (Doc : Lines.Vector; Start : Positive; Want : Lines.Vector) return String
   is
      --  Compare Want with the page lines from Start. Name the first line.
   begin
      for I in 1 .. Natural (Want.Length) loop
         if Start + I - 1 > Natural (Doc.Length)
           or else Doc (Start + I - 1) /= Want (I)
         then
            return Page_Path & " line " & Image (Start + I - 1)
              & " differs: " & Want (I);
         end if;
      end loop;
      if Start + Natural (Want.Length) <= Natural (Doc.Length)
        and then not Starts (Doc (Start + Natural (Want.Length)), "```")
      then
         return Page_Path & " line " & Image (Start + Natural (Want.Length))
           & " has extra text";
      end if;
      return "";
   end First_Difference;

   function Split (Text : String) return Lines.Vector is
      Result : Lines.Vector;
      First  : Positive := Text'First;
   begin
      for I in Text'Range loop
         if Text (I) = Character'Val (10) then
            Result.Append (Text (First .. I - 1));
            First := I + 1;
         end if;
      end loop;
      return Result;
   end Split;

   function Code_Lines return Lines.Vector is
      Source : constant Lines.Vector := Read (Code_Path);
      Result : Lines.Vector;
      From   : constant Natural := Find (Source, "      --  begin example");
      To     : constant Natural := Find (Source, "      --  end example");
   begin
      AUnit.Assertions.Assert (From > 0 and then To > From, "example marks");
      for I in From + 1 .. To - 1 loop
         Result.Append (Source (I) (Source (I)'First + 6 .. Source (I)'Last));
      end loop;
      return Result;
   end Code_Lines;

   procedure Check_Example_Code (Doc : Lines.Vector) is
      Head  : constant Natural := Find (Doc, "## Example");
      Start : constant Natural := Find (Doc, "```ada", Head) + 1;
      Diff  : constant String := First_Difference (Doc, Start, Code_Lines);
   begin
      AUnit.Assertions.Assert (Head > 0, "the page has an Example section");
      AUnit.Assertions.Assert (Diff = "", Diff);
   end Check_Example_Code;

   procedure Check_Example_Output (Doc : Lines.Vector) is
      Mark  : constant Natural :=
        Find (Doc, "<!-- expected output of " & Code_Path);
      Diff  : constant String :=
        First_Difference (Doc, Mark + 2, Split (Example_Output.Text));
   begin
      AUnit.Assertions.Assert (Mark > 0, "the page marks the output");
      AUnit.Assertions.Assert (Diff = "", Diff);
   end Check_Example_Output;

   procedure Check_Changed_Line (Doc : Lines.Vector) is
      --  A changed output line is found, and its line number is named.
      Mark    : constant Natural :=
        Find (Doc, "<!-- expected output of " & Code_Path);
      Changed : Lines.Vector := Split (Example_Output.Text);
      Diff    : constant String :=
        (if Changed.Is_Empty then ""
         else First_Difference (Doc, Mark + 2, Changed));
   begin
      AUnit.Assertions.Assert (not Changed.Is_Empty, "the output has lines");
      Changed.Replace_Element (1, Changed (1) & " changed");
      declare
         Bad : constant String :=
           First_Difference (Doc, Mark + 2, Changed);
      begin
         AUnit.Assertions.Assert
           (Diff = "" and then Bad = Page_Path & " line " & Image (Mark + 2)
              & " differs: " & Changed (1),
            "a changed line is named: " & Bad);
      end;
   end Check_Changed_Line;

   type Name_Array is array (Positive range <>) of access constant String;

   function N (Item : aliased String) return access constant String
   is (Item'Unrestricted_Access);

   Names : constant array (1 .. 39) of access constant String :=
     [new String'("Gamma"), new String'("Ln_Gamma"), new String'("Gamma_Sign"),
      new String'("Beta"), new String'("Ln_Beta"), new String'("Gamma_Ratio"),
      new String'("Pochhammer"), new String'("Ln_Pochhammer"),
      new String'("Binomial"), new String'("Ln_Binomial"), new String'("Erf"),
      new String'("Erfc"), new String'("Erfcx"), new String'("Dawson"),
      new String'("Erfi"), new String'("Ln_Erfc"), new String'("Normal_Cdf"),
      new String'("Ln_Normal_Cdf"), new String'("Gamma_P"),
      new String'("Gamma_Q"), new String'("Expint_En"),
      new String'("Expint_E1"), new String'("Gamma_P_Inv"),
      new String'("Gamma_Q_Inv"), new String'("Beta_Inc"),
      new String'("Beta_Inc_C"), new String'("Student_T_Cdf"),
      new String'("F_Cdf"), new String'("F_Sf"), new String'("Binomial_Cdf"),
      new String'("Beta_Inc_Inv"), new String'("Digamma"),
      new String'("Trigamma"), new String'("Polygamma"),
      new String'("Hurwitz_Zeta"), new String'("Zeta"), new String'("Zetac"),
      new String'("Dilog"), new String'("Dirichlet_Eta")];
   --  Every public function of the Ada units, in the order of the page.

   procedure Check_Sections (Doc : Lines.Vector) is
      Fields : constant array (1 .. 4) of access constant String :=
        [new String'("**Ada call:**"), new String'("**Units:**"),
         new String'("**It fails when:**"), new String'("**Example:**")];
   begin
      for Name of Names loop
         declare
            Head : constant Natural := Find (Doc, "### " & Name.all);
            Stop : Natural;
         begin
            AUnit.Assertions.Assert
              (Head > 0, "docs/ada.md has no section for " & Name.all);
            Stop := Find (Doc, "#", Head + 1);
            for Field of Fields loop
               declare
                  Hit : constant Natural := Find (Doc, Field.all, Head);
               begin
                  AUnit.Assertions.Assert
                    (Hit > Head and then Hit < Stop,
                     "section " & Name.all & " has no " & Field.all);
               end;
            end loop;
         end;
      end loop;
   end Check_Sections;

   procedure Check_Alire is
      File : constant Lines.Vector := Read (Alire);
      Keys : constant array (1 .. 9) of access constant String :=
        [new String'("description = "), new String'("long-description = "),
         new String'("website = "), new String'("authors = "),
         new String'("maintainers = "), new String'("licenses = "),
         new String'("tags = "), new String'("maintainers-logins = "),
         new String'("name = ")];
      Line : constant Natural := Find (File, "description = """);
   begin
      for Key of Keys loop
         AUnit.Assertions.Assert
           (Find (File, Key.all) > 0, Alire & " has no " & Key.all);
      end loop;
      AUnit.Assertions.Assert (Line > 0, "description line");
      --  The line is: description = "text" (15 characters around the text).
      AUnit.Assertions.Assert
        (File (Line)'Length - 15 <= 72, "the description is over 72 characters");
      AUnit.Assertions.Assert
        (Find (File, "maintainers = [""Kevin J. Rice <info@ricemath.com>""]")
         > 0, "maintainer");
   end Check_Alire;

   Doc : constant Lines.Vector := Read (Page_Path);
begin
   Check_Example_Code (Doc);
   Check_Example_Output (Doc);
   Check_Changed_Line (Doc);
   Check_Sections (Doc);
   Check_Alire;
end Docs_Tests;
