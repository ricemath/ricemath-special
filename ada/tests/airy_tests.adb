with AUnit.Assertions;
with Ada.Strings.Unbounded;
with Fixture_Reader;
with Ricemath_Special.Airy;

procedure Airy_Tests with SPARK_Mode => Off is
   --  Float arithmetic is tested, not proved.
   use Fixture_Reader;
   use Ada.Strings.Unbounded;

   package A64 is new Ricemath_Special.Airy (Long_Float);
   package A32 is new Ricemath_Special.Airy (Float);

   generic
      type Real is digits <>;
      with package A is new Ricemath_Special.Airy (Real);
   procedure Run (Path : String; Unit : Long_Float);
   --  Given a fixture table, when replayed, then every row agrees.

   procedure Run (Path : String; Unit : Long_Float) is
      Data : constant Read_Result := Read (Path);

      function Call (Name : String; X : Real) return A.R.Result is
         Q  : A.Quad;
         St : A.R.Result;
      begin
         if Name = "airy_ai" then
            return A.Airy_Ai (X);
         elsif Name = "airy_aip" then
            return A.Airy_Aip (X);
         elsif Name = "airy_bi" then
            return A.Airy_Bi (X);
         elsif Name = "airy_bip" then
            return A.Airy_Bip (X);
         elsif Name = "airy_aie" then
            return A.Airy_Aie (X);
         elsif Name = "airy_aipe" then
            return A.Airy_Aipe (X);
         elsif Name = "airy_bie" then
            return A.Airy_Bie (X);
         elsif Name = "airy_bipe" then
            return A.Airy_Bipe (X);
         elsif Name = "airy" then
            A.Airy (X, Q, St);
            return (if St.Ok then A.R.Success (Q.Ai) else St);
         elsif Name = "airy_scaled" then
            A.Airy_Scaled (X, Q, St);
            return (if St.Ok then A.R.Success (Q.Ai) else St);
         end if;
         declare
            V : A.Real_Array (1 .. Natural (Long_Float (X)));
         begin
            if Name = "airy_ai_zeros" then
               A.Airy_Ai_Zeros (V, St);
            elsif Name = "airy_aip_zeros" then
               A.Airy_Aip_Zeros (V, St);
            elsif Name = "airy_bi_zeros" then
               A.Airy_Bi_Zeros (V, St);
            else
               A.Airy_Bip_Zeros (V, St);
            end if;
            return (if St.Ok then A.R.Success (V (V'Last)) else St);
         end;
      end Call;

      CF, CX, CE, CO, CS, CK : Natural;
      Rows, Bad              : Natural := 0;
      First                  : Unbounded_String;
   begin
      AUnit.Assertions.Assert (Data.Ok, Path & " is readable");
      CF := Col (Data.Data, "function");
      CX := Col (Data.Data, "x");
      CE := Col (Data.Data, "error");
      CO := Col (Data.Data, "o");
      CS := Col (Data.Data, "scale");
      CK := Col (Data.Data, "k");
      for Row of Data.Data.Rows loop
         declare
            Name : constant String := To_String (Row (CF));
            Res  : constant A.R.Result :=
              Call (Name, Real (Num (To_String (Row (CX)))));
            Err  : constant String := To_String (Row (CE));
            Os   : constant String := To_String (Row (CO));
         begin
            Rows := Rows + 1;
            if Err /= "-" then
               if Res.Ok then
                  Bad := Bad + 1;
                  Append (First, Name & ": expected " & Err & "; ");
               end if;
            elsif not Res.Ok then
               Bad := Bad + 1;
               Append (First, Name & ": unexpected error; ");
            elsif not (abs (Long_Float (Res.Value) - Num (Os))
                       <= Num (To_String (Row (CK)))
                          * Unit
                          * Num (To_String (Row (CS))))
            then
               Bad := Bad + 1;
               Append
                 (First, Name & " " & To_String (Row (CX)) & ": differs; ");
            end if;
         end;
      end loop;
      AUnit.Assertions.Assert (Rows > 150, Path & " rows found");
      AUnit.Assertions.Assert
        (Bad = 0, Path & " replay: " & To_String (First));
   end Run;

   procedure Run64 is new Run (Long_Float, A64);
   procedure Run32 is new Run (Float, A32);
begin
   Run64 ("tests/data/airy/airy.tsv", 2.0**(-52));
   Run32 ("tests/data/airy/airy_f32.tsv", 2.0**(-23));
   --  Given an invalid input, when a function is called, then it fails.
   AUnit.Assertions.Assert (not A64.Airy_Ai (Num ("inf")).Ok, "ai inf");
   AUnit.Assertions.Assert (not A64.Airy_Aie (-1.0).Ok, "aie negative");
   AUnit.Assertions.Assert (not A32.Airy_Bi (200.0).Ok, "bi f32 overflow");
   declare
      Q  : A64.Quad;
      St : A64.R.Result;
      V  : A64.Real_Array (1 .. 100_001);
   begin
      A64.Airy (Num ("nan"), Q, St);
      AUnit.Assertions.Assert (not St.Ok, "airy nan");
      A64.Airy_Ai_Zeros (V, St);
      AUnit.Assertions.Assert (not St.Ok, "too many zeros");
   end;
end Airy_Tests;
