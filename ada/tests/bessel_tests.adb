with AUnit.Assertions;
with Ada.Strings.Unbounded;
with Fixture_Reader;
with Ricemath_Special.Bessel;

procedure Bessel_Tests with SPARK_Mode => Off is
   --  Float arithmetic is tested, not proved.
   use Fixture_Reader;
   use Ada.Strings.Unbounded;

   package B64 is new Ricemath_Special.Bessel (Long_Float);
   package B32 is new Ricemath_Special.Bessel (Float);

   generic
      type Real is digits <>;
      with package B is new Ricemath_Special.Bessel (Real);
   procedure Run (Path : String; Unit : Long_Float);
   --  Given a fixture table, when replayed, then every row agrees.
   --  The table has the argument in column x and the bound k * eps * scale
   --  (the shared replay helper reads another layout, so the loop is here).

   procedure Run (Path : String; Unit : Long_Float) is
      Data : constant Read_Result := Read (Path);

      function Call (Name : String; X : Real) return B.R.Result is
      begin
         if Name = "bessel_j0" then return B.Bessel_J0 (X);
         elsif Name = "bessel_j1" then return B.Bessel_J1 (X);
         elsif Name = "bessel_y0" then return B.Bessel_Y0 (X);
         elsif Name = "bessel_y1" then return B.Bessel_Y1 (X);
         elsif Name = "bessel_i0" then return B.Bessel_I0 (X);
         elsif Name = "bessel_i1" then return B.Bessel_I1 (X);
         elsif Name = "bessel_i0e" then return B.Bessel_I0e (X);
         elsif Name = "bessel_i1e" then return B.Bessel_I1e (X);
         elsif Name = "bessel_k0" then return B.Bessel_K0 (X);
         elsif Name = "bessel_k1" then return B.Bessel_K1 (X);
         elsif Name = "bessel_k0e" then return B.Bessel_K0e (X);
         elsif Name = "bessel_k1e" then return B.Bessel_K1e (X);
         end if;
         return B.R.Fail (Ricemath_Special.No_Value_Error ("unknown"));
      end Call;

      CF : Natural;
      CX : Natural;
      CE : Natural;
      CO : Natural;
      CS : Natural;
      CK : Natural;
      Rows, Bad : Natural := 0;
      First : Unbounded_String;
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
            Known : constant Boolean :=
              Name in "bessel_j0" | "bessel_j1" | "bessel_y0" | "bessel_y1"
                | "bessel_i0" | "bessel_i1" | "bessel_i0e" | "bessel_i1e"
                | "bessel_k0" | "bessel_k1" | "bessel_k0e" | "bessel_k1e";
         begin
            if Known then
               declare
                  Res : constant B.R.Result :=
                    Call (Name, Real (Num (To_String (Row (CX)))));
                  Err : constant String := To_String (Row (CE));
                  O   : constant Long_Float := Num (To_String (Row (CO)));
                  Bnd : constant Long_Float :=
                    Num (To_String (Row (CK))) * Unit
                    * Num (To_String (Row (CS)));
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
                  elsif not (abs (Long_Float (Res.Value) - O) <= Bnd) then
                     Bad := Bad + 1;
                     Append (First, Name & ": route O differs; ");
                  end if;
               end;
            end if;
         end;
      end loop;
      AUnit.Assertions.Assert (Rows > 100, Path & " rows found");
      AUnit.Assertions.Assert
        (Bad = 0, Path & " replay: " & To_String (First));
   end Run;

   procedure Run64 is new Run (Long_Float, B64);
   procedure Run32 is new Run (Float, B32);
begin
   Run64 ("tests/data/bessel/bessel.tsv", 2.0**(-52));
   Run32 ("tests/data/bessel/bessel_f32.tsv", 2.0**(-23));
   --  Given an invalid input, when a function is called, then it fails.
   AUnit.Assertions.Assert (not B64.Bessel_J0 (Num ("inf")).Ok, "j0 inf");
   AUnit.Assertions.Assert (not B64.Bessel_Y0 (0.0).Ok, "y0 pole");
   AUnit.Assertions.Assert (not B64.Bessel_K1 (-1.0).Ok, "k1 negative");
   AUnit.Assertions.Assert (not B32.Bessel_I0 (800.0).Ok, "i0 f32 overflow");
end Bessel_Tests;
