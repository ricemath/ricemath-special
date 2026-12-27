with Ada.Text_IO;
with Ada.Unchecked_Conversion;
with Interfaces;
with Ada.Strings.Fixed;

package body Fixture_Reader is

   function Split (Line : String) return Field_Vectors.Vector is
      Result : Field_Vectors.Vector;
      Start  : Positive := Line'First;
   begin
      for I in Line'Range loop
         if Line (I) = ASCII.HT then
            Result.Append (To_Unbounded_String (Line (Start .. I - 1)));
            Start := I + 1;
         end if;
      end loop;
      Result.Append (To_Unbounded_String (Line (Start .. Line'Last)));
      return Result;
   end Split;

   function Image (N : Natural) return String
   is (Ada.Strings.Fixed.Trim (Natural'Image (N), Ada.Strings.Left));

   function Read (Path : String) return Read_Result is
      File   : Ada.Text_IO.File_Type;
      Data   : Table;
      Number : Natural := 0;
      Header : Boolean := False;
   begin
      begin
         Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      exception
         when Ada.Text_IO.Name_Error | Ada.Text_IO.Use_Error =>
            return
              (Ok      => False,
               Line    => 0,
               Message => To_Unbounded_String ("cannot open " & Path));
      end;
      while not Ada.Text_IO.End_Of_File (File) loop
         Number := Number + 1;
         declare
            Text : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Text'Length > 0 and then Text (Text'First) = '#' then
               null;
            elsif not Header then
               Data.Columns := Split (Text);
               Header := True;
            else
               declare
                  Fields : constant Field_Vectors.Vector := Split (Text);
               begin
                  if Natural (Fields.Length) /= Natural (Data.Columns.Length)
                  then
                     Ada.Text_IO.Close (File);
                     return
                       (Ok      => False,
                        Line    => Number,
                        Message =>
                          To_Unbounded_String
                            ("fixture line "
                             & Image (Number)
                             & ": got "
                             & Image (Natural (Fields.Length))
                             & " fields, want "
                             & Image (Natural (Data.Columns.Length))));
                  end if;
                  Data.Rows.Append (Fields);
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      if not Header then
         return
           (Ok      => False,
            Line    => 0,
            Message => To_Unbounded_String ("fixture has no header"));
      end if;
      return (Ok => True, Data => Data);
   end Read;

   function Col (T : Table; Name : String) return Natural is
   begin
      for I in 1 .. Natural (T.Columns.Length) loop
         if To_String (T.Columns (I)) = Name then
            return I;
         end if;
      end loop;
      return 0;
   end Col;

   function Num (Field : String) return Long_Float is
      function From_Bits is new
        Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Long_Float);
      Inf : constant Long_Float := From_Bits (16#7FF0_0000_0000_0000#);
      NaN : constant Long_Float := From_Bits (16#7FF8_0000_0000_0000#);
   begin
      if Field = "nan" then
         return NaN;
      elsif Field = "inf" then
         return Inf;
      elsif Field = "-inf" then
         return -Inf;
      end if;
      declare
         Mark : constant Natural := Ada.Strings.Fixed.Index (Field, "e");
      begin
         if Mark > 0 and then Ada.Strings.Fixed.Index (Field, ".") = 0 then
            return
              Long_Float'Value
                (Field (Field'First .. Mark - 1)
                 & ".0"
                 & Field (Mark .. Field'Last));
         end if;
         return Long_Float'Value (Field);
      end;
   end Num;

   function Replay
     (T    : Table;
      Name : String;
      F    : Fixture_Function;
      Unit : Long_Float := 2.0**(-52)) return Report
   is
      Eps    : constant Long_Float := Unit;
      CF     : constant Natural := Col (T, "function");
      CE     : constant Natural := Col (T, "error");
      CO     : constant Natural := Col (T, "o");
      CS     : constant Natural := Col (T, "scale");
      CK     : constant Natural := Col (T, "k");
      CX     : constant Natural := Col (T, "x");
      Result : Report;

      procedure Fail (Text : String) is
      begin
         Result.Failures := Result.Failures + 1;
         if Result.Failures = 1 then
            Result.First_Failure := To_Unbounded_String (Text);
         end if;
      end Fail;
   begin
      for Row of T.Rows loop
         if To_String (Row (CF)) = Name then
            Result.Rows := Result.Rows + 1;
            declare
               Given : Args (1 .. 3);
               Count : Natural := 0;
            begin
               for C in 1 .. 3 loop
                  --  A missing aN column is an absent argument.
                  if Col (T, "a" & Image (C)) > 0
                    and then not Is_Absent
                                   (To_String (Row (Col (T, "a" & Image (C)))))
                  then
                     Count := Count + 1;
                     Given (Count) :=
                       Num (To_String (Row (Col (T, "a" & Image (C)))));
                  end if;
               end loop;
               declare
                  Got : constant Outcome := F (Given (1 .. Count));
                  Err : constant String := To_String (Row (CE));
               begin
                  if Err /= "-" then
                     Result.Error_Rows := Result.Error_Rows + 1;
                     if Got.Ok then
                        Fail (Name & ": expected " & Err);
                     end if;
                  elsif not Got.Ok then
                     Fail (Name & ": unexpected error");
                  else
                     declare
                        O     : constant Long_Float :=
                          Num (To_String (Row (CO)));
                        Bound : constant Long_Float :=
                          Num (To_String (Row (CK)))
                          * Eps
                          * Num (To_String (Row (CS)));
                        Xs    : constant String := To_String (Row (CX));
                     begin
                        if not (abs (Got.Value - O) <= Bound) then
                           Fail (Name & ": route O differs");
                        end if;
                        if not Is_Absent (Xs) then
                           Result.X_Rows := Result.X_Rows + 1;
                           if not (abs (Got.Value - Num (Xs))
                                   <= Bound + abs (Num (Xs) - O))
                           then
                              Fail (Name & ": route X differs");
                           end if;
                        end if;
                     end;
                  end if;
               end;
            end;
         end if;
      end loop;
      return Result;
   end Replay;

end Fixture_Reader;
