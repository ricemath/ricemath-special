with Ada.Numerics.Long_Elementary_Functions;
with Ada.Strings.Unbounded;
with Ada.Text_IO;
with AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Special.Zeta_Complex;

procedure Zeta_Complex_Tests with SPARK_Mode => Off is
   --  Float arithmetic is tested, not proved.
   use Ricemath_Special;
   use Ada.Numerics.Long_Elementary_Functions;
   use Ada.Strings.Unbounded;

   package Z64 is new Ricemath_Special.Zeta_Complex (Long_Float);
   package Z32 is new Ricemath_Special.Zeta_Complex (Float);

   procedure Check (Ok : Boolean; Message : String);
   procedure Check (Ok : Boolean; Message : String) is
   begin
      if not Ok then
         Ada.Text_IO.Put_Line ("failed: " & Message);
      end if;
      AUnit.Assertions.Assert (Ok, Message);
   end Check;
   --  The message names the reference row that failed.

   type Row is record
      F              : Unbounded_String;
      A, B, C, D     : Long_Float;
      Want_Re, Want_Im : Long_Float;
   end record;

   function Field
     (L : Fixture_Reader.Field_Vectors.Vector; N : Positive) return String
   is (To_String (L (N)));

   function Rel (Re, Im : Long_Float; R : Row) return Long_Float
   is (Sqrt ((Re - R.Want_Re) ** 2 + (Im - R.Want_Im) ** 2)
       / Long_Float'Max (1.0, Sqrt (R.Want_Re ** 2 + R.Want_Im ** 2)));

   --  Run Each on every row of function Name in the table of Path.
   generic
      with procedure Each (R : Row; Label : String);
   procedure For_Rows (Path, Name : String);

   procedure For_Rows (Path, Name : String) is
      Data  : constant Fixture_Reader.Read_Result :=
        Fixture_Reader.Read (Path);
      Count : Natural := 0;
   begin
      Check (Data.Ok, "reading " & Path);
      for L of Data.Data.Rows loop
         if Field (L, 1) = Name then
            Count := Count + 1;
            Each
              ((F       => L (1),
                A       => Fixture_Reader.Num (Field (L, 2)),
                B       => Fixture_Reader.Num (Field (L, 3)),
                C       => Fixture_Reader.Num (Field (L, 4)),
                D       => Fixture_Reader.Num (Field (L, 5)),
                Want_Re => Fixture_Reader.Num (Field (L, 6)),
                Want_Im => Fixture_Reader.Num (Field (L, 7))),
               Name & " " & Field (L, 2) & " " & Field (L, 3));
         end if;
      end loop;
      Check (Count > 0, "rows of " & Name);
   end For_Rows;

   Main  : constant String := "tests/data/zeta_complex/zeta_complex.tsv";
   Chars : constant String :=
     "tests/data/zeta_complex/dirichlet_characters.tsv";

   procedure Zeta_Row (R : Row; Label : String) is
      V : constant Z64.Complex_Result := Z64.Zeta_Complex (R.A, R.B);
   begin
      Check (V.Ok, Label);
      Check (Rel (V.Re, V.Im, R) <= 1.0e-9, Label);
   end Zeta_Row;

   procedure Hurwitz_Row (R : Row; Label : String) is
      V : constant Z64.Complex_Result :=
        Z64.Hurwitz_Zeta_Complex (R.A, R.B, R.C);
   begin
      Check (V.Ok, Label);
      Check (Rel (V.Re, V.Im, R) <= 1.0e-10, Label);
   end Hurwitz_Row;

   procedure Theta_Row (R : Row; Label : String) is
      V : constant Z64.R.Result := Z64.Riemann_Siegel_Theta (R.A);
   begin
      Check (V.Ok, Label);
      Check
        (abs (V.Value - R.Want_Re) / Long_Float'Max (1.0, abs R.Want_Re)
         <= 1.0e-10,
         Label);
   end Theta_Row;

   procedure Hardy_Row (R : Row; Label : String) is
      V : constant Z64.R.Result := Z64.Hardy_Z (R.A);
   begin
      Check (V.Ok, Label);
      Check
        (abs (V.Value - R.Want_Re) <= (if R.A < 1.0e4 then 1.0e-9 else 5.0e-8),
         Label);
   end Hardy_Row;

   procedure Gram_Row (R : Row; Label : String) is
      V : constant Z64.R.Result := Z64.Gram_Point (Integer (R.A));
   begin
      Check (V.Ok, Label);
      Check (abs (V.Value - R.Want_Re) < 1.0e-8, Label);
   end Gram_Row;

   procedure Zero_Row (R : Row; Label : String) is
      V : constant Z64.R.Result := Z64.Zeta_Zero (Integer (R.A));
   begin
      Check (V.Ok, Label);
      Check (abs (V.Value - R.Want_Re) < 1.0e-7, Label);
   end Zero_Row;

   procedure Stieltjes_Row (R : Row; Label : String) is
      V : constant Z64.R.Result := Z64.Stieltjes_Gamma (Integer (R.A));
   begin
      Check (V.Ok, Label);
      Check
        (abs (V.Value - R.Want_Re)
         <= 1.0e-15 * Long_Float'Max (1.0, abs R.Want_Re),
         Label);
   end Stieltjes_Row;

   procedure Value_Row (R : Row; Label : String) is
      C : constant Z64.Character_Result :=
        Z64.Make_Character (Integer (R.A), Integer (R.B));
   begin
      Check (C.Ok, Label);
      declare
         V : constant Z64.Complex_Result := Z64.Value (C.Chi, Integer (R.C));
      begin
         Check (V.Ok, Label);
         Check
           (Sqrt ((V.Re - R.Want_Re) ** 2 + (V.Im - R.Want_Im) ** 2) < 1.0e-14,
            Label);
      end;
   end Value_Row;

   procedure Props_Row (R : Row; Label : String) is
      C : constant Z64.Character_Result :=
        Z64.Make_Character (Integer (R.A), Integer (R.B));
   begin
      Check (C.Ok, Label);
      Check (Z64.Order (C.Chi) = Natural (R.C), Label & " order");
      Check (Z64.Conductor (C.Chi) = Natural (R.D), Label & " conductor");
      Check (Z64.Is_Even (C.Chi) = (R.Want_Re > 0.5), Label & " even");
      Check
        (Z64.Is_Principal (C.Chi) = (R.Want_Im > 0.5), Label & " principal");
   end Props_Row;

   procedure L_Row (R : Row; Label : String) is
      C : constant Z64.Character_Result :=
        Z64.Make_Character (Integer (R.A), Integer (R.B));
   begin
      Check (C.Ok, Label);
      declare
         V : constant Z64.Complex_Result := Z64.Dirichlet_L (R.C, R.D, C.Chi);
      begin
         Check (V.Ok, Label);
         Check (Rel (V.Re, V.Im, R) < 1.0e-9, Label);
      end;
   end L_Row;

   procedure Zeta_Rows is new For_Rows (Zeta_Row);
   procedure Hurwitz_Rows is new For_Rows (Hurwitz_Row);
   procedure Theta_Rows is new For_Rows (Theta_Row);
   procedure Hardy_Rows is new For_Rows (Hardy_Row);
   procedure Gram_Rows is new For_Rows (Gram_Row);
   procedure Zero_Rows is new For_Rows (Zero_Row);
   procedure Stieltjes_Rows is new For_Rows (Stieltjes_Row);
   procedure Value_Rows is new For_Rows (Value_Row);
   procedure Props_Rows is new For_Rows (Props_Row);
   procedure L_Rows is new For_Rows (L_Row);

   procedure Invalid_Inputs is
      Chi5 : constant Z64.Character_Result := Z64.Make_Character (5, 2);
      Prin : constant Z64.Character_Result := Z64.Make_Character (5, 1);
      Nan  : Long_Float := Long_Float'Last;
   begin
      Nan := Nan * 2.0;
      Check
        (Z64.Zeta_Complex (1.0, 0.0).Failure.Kind = No_Value, "pole of zeta");
      Check
        (Z64.Zeta_Complex (300.0, 0.0).Failure.Kind = Invalid_Input, "re");
      Check
        (Z64.Zeta_Complex (0.5, 10_001.0).Failure.Kind = Invalid_Input, "im");
      Check (not Z64.Zeta_Complex (Nan, 0.0).Ok, "infinite re");
      Check
        (not Z64.Hurwitz_Zeta_Complex (2.0, 0.0, 0.0).Ok, "hurwitz a = 0");
      Check
        (not Z64.Hurwitz_Zeta_Complex (-1.0, 0.0, 1.0).Ok, "hurwitz re < 0");
      Check (not Z64.Riemann_Siegel_Theta (1.0e6 + 1.0).Ok, "theta range");
      Check (not Z64.Hardy_Z (Nan).Ok, "Z infinite");
      Check (not Z64.Gram_Point (-2).Ok, "gram n");
      Check (not Z64.Zeta_Zero (0).Ok, "zero 0");
      Check (not Z64.Zeta_Zero (10_001).Ok, "zero 10001");
      Check (not Z64.Stieltjes_Gamma (21).Ok, "stieltjes 21");
      Check (not Z64.Make_Character (0, 1).Ok, "q = 0");
      Check (not Z64.Make_Character (8, 2).Ok, "gcd");
      Check (not Z64.Dirichlet_L (-1.0, 0.0, Chi5.Chi).Ok, "L re");
      Check (not Z64.Dirichlet_L (0.5, 2000.0, Chi5.Chi).Ok, "L im");
      Check
        (Z64.Dirichlet_L (1.0, 0.0, Prin.Chi).Failure.Kind = No_Value,
         "L pole");
   end Invalid_Inputs;

   procedure Identities is
      Chi4 : constant Z64.Character_Result := Z64.Make_Character (4, 3);
      M1   : constant Z64.Complex_Result := Z64.Zeta_Complex (-1.0, 0.0);
      Triv : constant Z64.Complex_Result := Z64.Zeta_Complex (-2.0, 0.0);
      L1   : constant Z64.Complex_Result :=
        Z64.Dirichlet_L (1.0, 0.0, Chi4.Chi);
      F32  : constant Z32.Complex_Result := Z32.Zeta_Complex (2.0, 0.0);
   begin
      Check (Triv.Ok and then Triv.Re = 0.0 and then Triv.Im = 0.0, "trivial");
      Check (abs (M1.Re + 1.0 / 12.0) < 1.0e-14, "zeta(-1)");
      Check
        (L1.Ok and then abs (L1.Re - Ada.Numerics.Pi / 4.0) < 1.0e-14,
         "L(1, chi_4)");
      Check
        (F32.Ok and then abs (Long_Float (F32.Re) - 1.644_934) < 1.0e-5,
         "float zeta(2)");
      Check
        (Z64.Value (Chi4.Chi, 3).Re = -1.0 and then Z64.Order (Chi4.Chi) = 2,
         "chi_4");
   end Identities;
begin
   Zeta_Rows (Main, "zeta_complex");
   Hurwitz_Rows (Main, "hurwitz_zeta_complex");
   Theta_Rows (Main, "riemann_siegel_theta");
   Hardy_Rows (Main, "hardy_z");
   Gram_Rows (Main, "gram_point");
   Zero_Rows (Main, "zeta_zero");
   Stieltjes_Rows (Main, "stieltjes_gamma");
   Value_Rows (Chars, "dirichlet_value");
   Props_Rows (Chars, "dirichlet_props");
   L_Rows (Main, "dirichlet_l");
   Identities;
   Invalid_Inputs;
end Zeta_Complex_Tests;
