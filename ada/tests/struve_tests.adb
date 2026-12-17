with AUnit.Assertions;
with Ada.Strings.Unbounded;
with Fixture_Reader;
with Ricemath_Special.Struve;

procedure Struve_Tests with SPARK_Mode => Off is
   --  Float arithmetic is tested, not proved.
   use Fixture_Reader;

   package S64 is new Ricemath_Special.Struve (Long_Float);
   package S32 is new Ricemath_Special.Struve (Float);

   function Out64 (R : S64.R.Result) return Outcome;
   function Out64 (R : S64.R.Result) return Outcome is
   begin
      return (Ok => R.Ok, Value => (if R.Ok then R.Value else 0.0));
   end Out64;

   function Out32 (R : S32.R.Result) return Outcome;
   function Out32 (R : S32.R.Result) return Outcome is
   begin
      return
        (Ok    => R.Ok,
         Value => (if R.Ok then Long_Float (R.Value) else 0.0));
   end Out32;

   function H0_64 (A : Args) return Outcome is
     (Out64 (S64.Struve_H0 (A (A'First))));
   function H1_64 (A : Args) return Outcome is
     (Out64 (S64.Struve_H1 (A (A'First))));
   function L0_64 (A : Args) return Outcome is
     (Out64 (S64.Struve_L0 (A (A'First))));
   function L1_64 (A : Args) return Outcome is
     (Out64 (S64.Struve_L1 (A (A'First))));
   function H0_32 (A : Args) return Outcome is
     (Out32 (S32.Struve_H0 (Float (A (A'First)))));
   function H1_32 (A : Args) return Outcome is
     (Out32 (S32.Struve_H1 (Float (A (A'First)))));
   function L0_32 (A : Args) return Outcome is
     (Out32 (S32.Struve_L0 (Float (A (A'First)))));
   function L1_32 (A : Args) return Outcome is
     (Out32 (S32.Struve_L1 (Float (A (A'First)))));

   procedure One
     (T : Table; Name : String; F : Fixture_Function; Unit : Long_Float)
   is
      R : constant Report := Replay (T, Name, F, Unit);
   begin
      --  Given a fixture table, when replayed, then every row agrees.
      AUnit.Assertions.Assert (R.Rows > 0, Name & " rows found");
      AUnit.Assertions.Assert
        (R.Failures = 0,
         Name & " replay: "
         & Ada.Strings.Unbounded.To_String (R.First_Failure));
   end One;

   F64 : constant Read_Result := Read ("tests/data/struve/struve.tsv");
   F32 : constant Read_Result := Read ("tests/data/struve/struve_f32.tsv");

   procedure Check (Good : Boolean; Why : String) is
   begin
      AUnit.Assertions.Assert (Good, Why);
   end Check;
begin
   Check (F64.Ok and then F32.Ok, "fixtures read");
   One (F64.Data, "struve_h0", H0_64'Unrestricted_Access, 2.0 ** (-52));
   One (F64.Data, "struve_h1", H1_64'Unrestricted_Access, 2.0 ** (-52));
   One (F64.Data, "struve_l0", L0_64'Unrestricted_Access, 2.0 ** (-52));
   One (F64.Data, "struve_l1", L1_64'Unrestricted_Access, 2.0 ** (-52));
   One (F32.Data, "struve_h0", H0_32'Unrestricted_Access, 2.0 ** (-23));
   One (F32.Data, "struve_h1", H1_32'Unrestricted_Access, 2.0 ** (-23));
   One (F32.Data, "struve_l0", L0_32'Unrestricted_Access, 2.0 ** (-23));
   One (F32.Data, "struve_l1", L1_32'Unrestricted_Access, 2.0 ** (-23));
   --  Given parity and zero, when evaluated, then the Rust identities hold.
   Check (S64.Struve_H0 (0.0).Value = 0.0, "H0 zero");
   Check (S64.Struve_L1 (0.0).Value = 0.0, "L1 zero");
   Check (S64.Struve_H0 (-2.5).Value = -S64.Struve_H0 (2.5).Value, "H0 odd");
   Check (S64.Struve_H1 (-2.5).Value = S64.Struve_H1 (2.5).Value, "H1 even");
   Check (S64.Struve_L0 (-2.5).Value = -S64.Struve_L0 (2.5).Value, "L0 odd");
   Check (S64.Struve_L1 (-2.5).Value = S64.Struve_L1 (2.5).Value, "L1 even");
   Check (not S64.Struve_L0 (800.0).Ok, "L0 overflow");
   Check (not S32.Struve_L1 (200.0).Ok, "L1 f32 overflow");
end Struve_Tests;
