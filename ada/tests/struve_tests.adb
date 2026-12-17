with AUnit.Assertions;
with Ada.Strings.Unbounded;
with Fixture_Reader;
with Ricemath_Special.Struve;

procedure Struve_Tests with SPARK_Mode => Off is
   --  Float arithmetic is tested, not proved.
   use Fixture_Reader;

   package S64 is new Ricemath_Special.Struve (Long_Float);
   package S32 is new Ricemath_Special.Struve (Float);

   generic
      type Real is digits <>;
      with package S is new Ricemath_Special.Struve (Real);
   procedure Run (Path : String; Unit : Long_Float);
   --  Given a fixture table, when replayed, then every row agrees.

   procedure Run (Path : String; Unit : Long_Float) is
      Data : constant Read_Result := Read (Path);

      generic
         with function F (X : Real) return S.R.Result;
      function Adapt (A : Args) return Outcome;

      function Adapt (A : Args) return Outcome is
         R : constant S.R.Result := F (Real (A (A'First)));
      begin
         return
           (Ok    => R.Ok,
            Value => (if R.Ok then Long_Float (R.Value) else 0.0));
      end Adapt;

      function H0 is new Adapt (S.Struve_H0);
      function H1 is new Adapt (S.Struve_H1);
      function L0 is new Adapt (S.Struve_L0);
      function L1 is new Adapt (S.Struve_L1);

      procedure One (Name : String; F : Fixture_Function) is
         R : constant Report := Replay (Data.Data, Name, F, Unit);
      begin
         AUnit.Assertions.Assert (R.Rows > 0, Name & " rows found");
         AUnit.Assertions.Assert
           (R.Failures = 0,
            Name & " replay: "
            & Ada.Strings.Unbounded.To_String (R.First_Failure));
      end One;
   begin
      AUnit.Assertions.Assert (Data.Ok, "fixtures read");
      One ("struve_h0", H0'Unrestricted_Access);
      One ("struve_h1", H1'Unrestricted_Access);
      One ("struve_l0", L0'Unrestricted_Access);
      One ("struve_l1", L1'Unrestricted_Access);
   end Run;

   procedure Run64 is new Run (Long_Float, S64);
   procedure Run32 is new Run (Float, S32);

   procedure Check (Good : Boolean; Why : String) is
   begin
      AUnit.Assertions.Assert (Good, Why);
   end Check;
begin
   Run64 ("tests/data/struve/struve.tsv", 2.0 ** (-52));
   Run32 ("tests/data/struve/struve_f32.tsv", 2.0 ** (-23));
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
