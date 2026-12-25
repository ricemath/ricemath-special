with AUnit.Assertions;
with Ada.Strings.Unbounded;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with Fixture_Reader;
with Ricemath_Special.Stable;

procedure Stable_Tests is
   --  Float arithmetic is tested, not proved.
   use Ricemath_Special;
   use Ada.Strings.Unbounded;

   generic
      type Real is digits <>;
   function Rows (Path : String) return Natural;

   function Rows (Path : String) return Natural is
      package S is new Ricemath_Special.Stable (Real);
      File  : Ada.Text_IO.File_Type;
      Count : Natural := 0;
      Bad   : Natural := 0;
      Unit  : constant Long_Float := Long_Float (Real'Epsilon);
      Floor : constant Long_Float := Long_Float (Real'Model_Small) * Unit;

      function Call
        (Name : String; A : S.Real_Array; Ok : out Boolean) return Real
      is
         procedure Take (Item : S.R.Result; Value : out Real) is
         begin
            Ok := Item.Ok;
            Value := (if Item.Ok then Item.Value else 0.0);
         end Take;
         V : Real := 0.0;
      begin
         Ok := True;
         if Name = "log1pexp" then
            return S.Log1p_Exp (A (1));
         elsif Name = "log1mexp" then
            Take (S.Log1m_Exp (A (1)), V);
         elsif Name = "logaddexp" then
            return S.Log_Add_Exp (A (1), A (2));
         elsif Name = "logsubexp" then
            Take (S.Log_Sub_Exp (A (1), A (2)), V);
         elsif Name = "logsumexp" then
            return S.Log_Sum_Exp (A);
         elsif Name = "logit" then
            Take (S.Logit (A (1)), V);
         elsif Name = "expit" then
            return S.Expit (A (1));
         elsif Name = "log_expit" then
            return S.Log_Expit (A (1));
         elsif Name = "xlogy" then
            return S.Xlogy (A (1), A (2));
         elsif Name = "xlog1py" then
            return S.Xlog1py (A (1), A (2));
         elsif Name = "entr" then
            return S.Entr (A (1));
         elsif Name = "rel_entr" then
            return S.Rel_Entr (A (1), A (2));
         elsif Name = "sinc" then
            return S.Sinc (A (1));
         elsif Name = "sinc_pi" then
            return S.Sinc_Pi (A (1));
         elsif Name = "cosm1" then
            return S.Cosm1 (A (1));
         elsif Name = "exprel" then
            return S.Exprel (A (1));
         elsif Name = "powm1" then
            Take (S.Powm1 (A (1), A (2)), V);
         elsif Name = "sqrt1pm1" then
            Take (S.Sqrt1pm1 (A (1)), V);
         elsif Name = "log1pmx" then
            Take (S.Log1pmx (A (1)), V);
         elsif Name = "hypot3" then
            return S.Hypot3 (A (1), A (2), A (3));
         else
            AUnit.Assertions.Assert (False, "unknown function " & Name);
         end if;
         return V;
      end Call;

      procedure Row (Line : String) is
         T1 : constant Natural :=
           Ada.Strings.Fixed.Index (Line, "" & ASCII.HT);
         T2 : constant Natural :=
           Ada.Strings.Fixed.Index (Line, "" & ASCII.HT, T1 + 1);
         Name : constant String := Line (Line'First .. T1 - 1);
         Text : constant String := Line (T1 + 1 .. T2 - 1);
         Want : constant String := Line (T2 + 1 .. Line'Last);
         A    : S.Real_Array (1 .. 3) := [others => 0.0];
         N    : Natural := 0;
         From : Positive := Text'First;
         Scale : Long_Float := 0.0;
         Ok   : Boolean;
         Got  : Real;
      begin
         for I in Text'First .. Text'Last + 1 loop
            if I > Text'Last or else Text (I) = ',' then
               N := N + 1;
               A (N) := Real (Fixture_Reader.Num (Text (From .. I - 1)));
               Scale := Long_Float'Max (Scale, abs Long_Float (A (N)));
               From := I + 1;
            end if;
         end loop;
         if Name /= "logsumexp" and then Name /= "logaddexp"
           and then Name /= "logsubexp"
         then
            Scale := 0.0;
         end if;
         Count := Count + 1;
         Got := Call (Name, A (1 .. N), Ok);
         if Want = "ERR" then
            if Ok then
               Bad := Bad + 1;
            end if;
         elsif not Ok then
            Bad := Bad + 1;
         else
            declare
               W : constant Long_Float := Fixture_Reader.Num (Want);
               Y : constant Long_Float := Long_Float (Got);
            begin
               if W /= W then
                  Bad := Bad + (if Y /= Y then 0 else 1);
               elsif abs W > Long_Float'Last
                 or else abs Y > Long_Float'Last
               then
                  Bad := Bad + (if Y = W then 0 else 1);
               elsif abs (Y - W) > 2.0 * Unit * abs W + Floor + Unit * Scale
               then
                  Bad := Bad + 1;
                  Ada.Text_IO.Put_Line ("out of tolerance: " & Line
                                        & " got" & Y'Image);
               end if;
            end;
         end if;
      end Row;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line'Length > 8 and then Line (Line'First) /= '#'
              and then Line (Line'First .. Line'First + 7) /= "function"
            then
               Row (Line);
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      AUnit.Assertions.Assert (Bad = 0, Path & " rows out of tolerance:"
                               & Bad'Image);
      return Count;
   end Rows;

   function Rows64 is new Rows (Long_Float);
   function Rows32 is new Rows (Float);

   package S64 is new Ricemath_Special.Stable (Long_Float);
begin
   --  Given the f64 and f32 reference files, when each row is replayed, then
   --  every value is within 2 eps and every ERR row is an error.
   AUnit.Assertions.Assert
     (Rows64 ("tests/data/stable.dat") >= 3000, "f64 rows");
   AUnit.Assertions.Assert
     (Rows32 ("tests/data/stable_f32.dat") >= 2000, "f32 rows");
   --  Given p = 2, when logit runs, then it is Invalid_Input for p.
   declare
      Got : constant S64.R.Result := S64.Logit (2.0);
   begin
      AUnit.Assertions.Assert
        (not Got.Ok and then Got.Failure.Kind = Invalid_Input
         and then To_String (Got.Failure.Name) = "p", "logit(2) is an error");
   end;
   --  Given weights 1 and -3, when logsumexp_weighted runs, then it gives
   --  ln 2 and sign -1.
   declare
      Got : constant S64.Weighted_Results.Result :=
        S64.Log_Sum_Exp_Weighted ([0.0, 0.0], [1.0, -3.0]);
   begin
      AUnit.Assertions.Assert
        (Got.Ok
         and then abs (Got.Value.Log - 0.693_147_180_559_945_3) < 1.0e-15
         and then Got.Value.Sign = -1.0, "weighted sum");
   end;
end Stable_Tests;
