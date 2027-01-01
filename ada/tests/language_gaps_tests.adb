with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;
with Ada.Text_IO;
with AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Special.Bessel;
with Ricemath_Special.Bulk;
with Ricemath_Special.Extended;
with Ricemath_Special.Uncertain;
with System;

procedure Language_Gaps_Tests with SPARK_Mode => Off is
   --  Float arithmetic and foreign calls are tested, not proved.
   use Ricemath_Special;
   use Fixture_Reader;
   use Ada.Strings.Unbounded;
   package B is new Ricemath_Special.Bessel (Long_Float);
   package E is new Ricemath_Special.Extended (Long_Float);
   package U is new Ricemath_Special.Uncertain (Long_Float);
   package K renames Ricemath_Special.Bulk;
   use type K.C_Int;
   use type K.Size;
   use type K.U64;
   use type K.Double;
   procedure Check (Good : Boolean; Label : String);
   procedure Check (Good : Boolean; Label : String) is
   begin
      AUnit.Assertions.Assert (Good, Label);
   end Check;
   function Field (Row : Field_Vectors.Vector; I : Positive) return String
   is (To_String (Row (I)));
   function Near (Got, Want, Tol : Long_Float) return Boolean
   is (abs (Got - Want) <= Tol * Long_Float'Max (abs Want, 1.0e-300));

   procedure Polylog_Replay is
      Data   : constant Read_Result := Read ("tests/data/polylog/polylog.tsv");
      Counts : array (1 .. 5) of Natural := [others => 0];
   begin
      Check (Data.Ok, "polylog readable");
      for Row of Data.Data.Rows loop
         declare
            Name : constant String := Field (Row, 1);
            S    : constant Long_Float := Num (Field (Row, 2));
            X    : constant Long_Float := Num (Field (Row, 3));
            Err  : constant String := Field (Row, 4);
            R    : E.R.Result;
            I    : Natural := 0;
         begin
            if Name = "fermi_dirac" then
               R := E.Fermi_Dirac (S, X);
               I := 1;
            elsif Name = "bose_einstein" then
               R := E.Bose_Einstein (S, X);
               I := 2;
            elsif Name = "fermi_dirac_half" then
               R := E.Fermi_Dirac_Half (X);
               I := 3;
            elsif Name = "fermi_dirac_minus_half" then
               R := E.Fermi_Dirac_Minus_Half (X);
               I := 4;
            elsif Name = "fermi_dirac_three_halves" then
               R := E.Fermi_Dirac_Three_Halves (X);
               I := 5;
            end if;
            if I /= 0 then
               Counts (I) := Counts (I) + 1;
               if R.Ok then
                  Check (Err in "-" | "NS-OK", Name & " expected error");
                  Check
                    (Near
                       (R.Value, Num (Field (Row, 5)), Num (Field (Row, 6))),
                     Name & " oracle");
               elsif Err = "NS-OK" then
                  Check
                    (R.Failure.Kind = No_Value
                     and then Ada.Strings.Fixed.Index
                                (To_String (R.Failure.Reason), "not supported")
                              > 0,
                     Name & " unsupported region");
               elsif Err = "NoValue" then
                  Check (R.Failure.Kind = No_Value, Name & " no value");
               else
                  Check
                    (R.Failure.Kind = Invalid_Input
                     and then Err
                              = "InvalidInput:" & To_String (R.Failure.Name),
                     Name & " input error");
               end if;
            end if;
         end;
      end loop;
      for Count of Counts loop
         Check (Count > 0, "each integral replayed");
      end loop;
   end Polylog_Replay;

   procedure Complex_Replay is
      Data   : constant Read_Result :=
        Read ("tests/data/faddeeva/faddeeva.tsv");
      Counts : array (1 .. 4) of Natural := [others => 0];
   begin
      Check (Data.Ok, "complex fixture readable");
      for Row of Data.Data.Rows loop
         declare
            Name : constant String := Field (Row, 1);
            Re   : constant Long_Float := Num (Field (Row, 2));
            Im   : constant Long_Float := Num (Field (Row, 3));
            R    : E.Complex_Result;
            I    : Natural := 0;
         begin
            if Name = "faddeeva_w" then
               R := E.Faddeeva_W (Re, Im);
               I := 1;
            elsif Name = "erf_complex" then
               R := E.Erf_Complex (Re, Im);
               I := 2;
            elsif Name = "erfc_complex" then
               R := E.Erfc_Complex (Re, Im);
               I := 3;
            elsif Name = "erfi_complex" then
               R := E.Erfi_Complex (Re, Im);
               I := 4;
            end if;
            if I /= 0 then
               Counts (I) := Counts (I) + 1;
               if Field (Row, 5) /= "-" then
                  Check (not R.Ok, Name & " expected error");
               else
                  Check (R.Ok, Name & " success");
                  declare
                     Bound : constant Long_Float :=
                       Num (Field (Row, 9))
                       * Long_Float'Model_Epsilon
                       * Num (Field (Row, 8));
                  begin
                     Check
                       (abs (R.Re - Num (Field (Row, 6))) <= Bound
                        and then abs (R.Im - Num (Field (Row, 7))) <= Bound,
                        Name & " complex oracle");
                  end;
               end if;
            end if;
         end;
      end loop;
      for Count of Counts loop
         Check (Count > 0, "each complex function replayed");
      end loop;
   end Complex_Replay;

   type Point is array (1 .. 6) of Long_Float;
   generic
      with procedure Each (Name : String; P : Point);
   procedure Compact_Replay (Path : String);
   procedure Compact_Replay (Path : String) is
      File : Ada.Text_IO.File_Type;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
            Tab  : constant Natural :=
              Ada.Strings.Fixed.Index (Line, ASCII.HT & "");
         begin
            if Line'Length > 0 and then Line (1) /= '#' and then Tab > 0 then
               declare
                  Name  : constant String := Line (1 .. Tab - 1);
                  First : constant Positive := Tab + 1;
                  Part  : Positive := First;
                  Index : Positive := 1;
                  P     : Point := [others => 0.0];
               begin
                  if Name in "hyp1f1" | "hyp1f1_regularized" | "hyp1f1_u" then
                     for I in First .. Line'Last + 1 loop
                        if I > Line'Last or else Line (I) in ',' | ';' then
                           --  Overflow references are only compared if the
                           --  C result is finite; preserve infinity as data.
                           begin
                              P (Index) := Num (Line (Part .. I - 1));
                           exception
                              when Constraint_Error =>
                                 P (Index) :=
                                   Num
                                     (if Line (Part) = '-'
                                      then "-inf"
                                      else "inf");
                           end;
                           Part := I + 1;
                           if I > Line'Last or else Line (I) = ';' then
                              Each (Name, P);
                              Index := 1;
                              P := [others => 0.0];
                           else
                              Index := Index + 1;
                           end if;
                        end if;
                     end loop;
                  end if;
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
   end Compact_Replay;
   Kummer_Counts : array (1 .. 3) of Natural := [others => 0];
   procedure Kummer_Point (Name : String; P : Point);
   procedure Kummer_Point (Name : String; P : Point) is
      R : E.R.Result;
   begin
      if Name = "hyp1f1_u" then
         Kummer_Counts (3) := Kummer_Counts (3) + 1;
         declare
            V : constant U.Result :=
              U.Hyp1f1 ((P (1), 0.0), (P (2), 0.0), (P (3), P (4)));
         begin
            Check (V.Ok, "measured Kummer success");
            Check (V.Item.Count = 0, "Kummer has no gradient");
            Check (Near (U.Value (V.Item), P (5), 1.0e-13), "Kummer value");
            Check
              (Near (U.Std_Dev (V.Item), abs P (6) * P (4), 1.0e-12),
               "Kummer spread");
         end;
         return;
      elsif Name = "hyp1f1" then
         Kummer_Counts (1) := Kummer_Counts (1) + 1;
         R := E.Hyp1f1 (P (1), P (2), P (3));
      else
         Kummer_Counts (2) := Kummer_Counts (2) + 1;
         R := E.Hyp1f1_Regularized (P (1), P (2), P (3));
      end if;
      if R.Ok then
         if Name /= "hyp1f1" or else P (5) < 0.5 then
            Check (Near (R.Value, P (4), 1.0e-13), Name & " oracle");
         end if;
      else
         Check (R.Failure.Kind = No_Value, Name & " expected No_Value");
         declare
            Reason      : constant String := To_String (R.Failure.Reason);
            Unsupported : constant Boolean :=
              (P (1) <= -25.0 and then P (3) in 5.0 .. 400.0)
              or else (P (1) >= 20.0 and then P (3) in -400.0 .. -5.0);
         begin
            Check
              (((Unsupported
                 or else (Name = "hyp1f1_regularized"
                          and then abs P (4) < 1.0e-12))
                and then Ada.Strings.Fixed.Index (Reason, "not supported") = 1)
               or else (abs P (4) > 1.0e300
                        and then Ada.Strings.Fixed.Index (Reason, "overflow")
                                 = 1),
               Name
               & " documented failure "
               & P (1)'Image
               & P (2)'Image
               & P (3)'Image
               & " "
               & Reason);
         end;
      end if;
   end Kummer_Point;
   procedure Kummer_Replay is new Compact_Replay (Kummer_Point);

   procedure Measured_Replay is
      File  : Ada.Text_IO.File_Type;
      Count : Natural := 0;
   begin
      Ada.Text_IO.Open
        (File,
         Ada.Text_IO.In_File,
         "tests/data/uncertain_reference_newer.tsv");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
            T1   : constant Natural :=
              Ada.Strings.Fixed.Index (Line, ASCII.HT & "");
         begin
            if T1 > 0 and then Line (1) /= '#' then
               declare
                  Name : constant String := Line (1 .. T1 - 1);
               begin
                  if Name
                     in "fermi_dirac_u"
                      | "fermi_dirac_propagate"
                      | "bose_einstein_u"
                      | "bose_einstein_propagate"
                  then
                     declare
                        T2    : constant Natural :=
                          Ada.Strings.Fixed.Index
                            (Line, ASCII.HT & "", T1 + 1);
                        T3    : constant Natural :=
                          Ada.Strings.Fixed.Index
                            (Line, ASCII.HT & "", T2 + 1);
                        Bar   : constant Natural :=
                          Ada.Strings.Fixed.Index (Line, "|");
                        S     : constant Long_Float :=
                          Num (Line (T1 + 1 .. Bar - 1));
                        X     : constant Long_Float :=
                          Num (Line (Bar + 1 .. T2 - 1));
                        Deriv : constant Long_Float :=
                          Num (Line (T3 + 3 .. Line'Last));
                        V     : constant U.Result :=
                          (if Name (1) = 'f'
                           then U.Fermi_Dirac ((S, 0.0), (X, 0.01))
                           else U.Bose_Einstein ((S, 0.0), (X, 0.01)));
                     begin
                        Count := Count + 1;
                        Check (V.Ok, Name & " success");
                        Check (V.Item.Count = 2, Name & " gradient count");
                        Check
                          (Near
                             (U.Value (V.Item),
                              Num (Line (T2 + 1 .. T3 - 1)),
                              1.0e-13),
                           Name & " nominal oracle");
                        Check
                          (Near (V.Item.Gradient (2), Deriv, 1.0e-12),
                           Name & " gradient oracle");
                        Check
                          (Near
                             (U.Std_Dev (V.Item), abs Deriv * 0.01, 1.0e-12),
                           Name & " spread oracle");
                     end;
                  end if;
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Check (Count = 8, "all four measured forms replayed");
      Check
        (not U.Fermi_Dirac ((0.5, 0.1), (0.3, 0.01)).Ok,
         "uncertain order rejected");
      Check
        (not U.Bose_Einstein ((0.5, 0.0), (-0.3, -0.01)).Ok,
         "negative deviation rejected");
      Check
        (not U.Hyp1f1 ((1.0, 0.1), (2.0, 0.0), (1.0, 0.01)).Ok,
         "uncertain Kummer parameter rejected");
   end Measured_Replay;

   procedure Bulk_Replay is
      Data                  : constant Read_Result :=
        Read ("tests/fixtures/values.tsv");
      X                     : aliased K.Values := [1 .. 6 => 0.0];
      Want                  : K.Values (X'Range);
      Got                   : K.Values (X'Range) := [others => -1.0];
      Status                : K.Statuses (X'Range) := [others => -1];
      Id                    : K.C_Int := -1;
      N                     : Natural := 0;
      Name                  : Text;
      Code                  : K.C_Int;
      Sum, Left, Right      : aliased K.Summary;
      Whole, Part_1, Part_2 : K.Bulk_Stats;
      V, M                  : K.Summary_Values;
      Mean                  : K.Double := 0.0;
   begin
      Check (K.Function_Count > 0, "function count");
      for I in 0 .. K.Function_Count - 1 loop
         K.Function_Name (I, Name, Code);
         Check (Code = 0, "valid function name");
         Check (K.Function_Arity (I) in 1 .. 3, "arity");
         if To_String (Name) = "gamma" then
            Id := I;
         end if;
      end loop;
      Check (Id >= 0, "find gamma");
      Check (K.Function_Arity (-1) < 0, "unknown arity");
      K.Function_Name (-1, Name, Code);
      Check (Code /= 0 and then Name.Length = 0, "unknown name");
      for Row of Data.Data.Rows loop
         if Field (Row, 1) = "gamma"
           and then Field (Row, Col (Data.Data, "error")) = "-"
           and then abs Num (Field (Row, Col (Data.Data, "o")))
                    in 0.01 .. 100.0
           and then N < X'Length
         then
            N := N + 1;
            X (N) := K.Double (Num (Field (Row, Col (Data.Data, "a1"))));
            Want (N) := K.Double (Num (Field (Row, Col (Data.Data, "o"))));
            Mean := Mean + Want (N) / K.Double (X'Length);
         end if;
      end loop;
      Check (N = X'Length, "bulk inputs from oracle");
      Check
        (K.Call_Batch (Id, [X'Unchecked_Access], Got, Status) = 0,
         "batch success");
      for I in X'Range loop
         Check
           (Status (I) = 0
            and then Near
                       (Long_Float (Got (I)), Long_Float (Want (I)), 1.0e-13),
            "bulk replay");
      end loop;
      Check
        (K.Call_Batch (-1, [X'Unchecked_Access], Got, Status) /= 0,
         "batch unknown id");
      Check (K.Call_Batch (Id, [null], Got, Status) /= 0, "null column");
      Check
        (K.Call_Batch (Id, [X'Unchecked_Access], Got, Status (1 .. 2)) /= 0,
         "shape mismatch");
      Check
        (K.Initialize_Summary (Sum) = 0
         and then K.Initialize_Summary (Left) = 0
         and then K.Initialize_Summary (Right) = 0,
         "initialize summaries");
      Whole.Struct_Size := K.Bulk_Stats'Size / System.Storage_Unit;
      Whole.Total := Sum'Address;
      Part_1.Struct_Size := Whole.Struct_Size;
      Part_1.Total := Left'Address;
      Part_2.Struct_Size := Whole.Struct_Size;
      Part_2.Total := Right'Address;
      Check
        (K.Call_Batch_Stats (Id, 0, [X'Unchecked_Access], Got, Status, Whole)
         = 0,
         "statistics batch");
      declare
         A  : aliased K.Values := X (1 .. 3);
         Bx : aliased K.Values := X (4 .. 6);
      begin
         Check
           (K.Call_Batch_Stats
              (Id,
               0,
               [A'Unchecked_Access],
               Got (1 .. 3),
               Status (1 .. 3),
               Part_1)
            = 0,
            "first chunk");
         Check
           (K.Call_Batch_Stats
              (Id,
               3,
               [Bx'Unchecked_Access],
               Got (4 .. 6),
               Status (4 .. 6),
               Part_2)
            = 0,
            "second chunk");
      end;
      Check (K.Bulk_Stats_Merge (Part_1, Part_2) = 0, "merge chunks");
      Check
        (K.Read_Summary (Sum, V) = 0 and then K.Read_Summary (Left, M) = 0,
         "summary values");
      Check
        (V.Count = 6
         and then M.Count = V.Count
         and then M.Failed = V.Failed
         and then M.Min_Row = V.Min_Row
         and then M.Max_Row = V.Max_Row,
         "merged counts and row indexes");
      Check
        (Near (Long_Float (V.Mean), Long_Float (Mean), 1.0e-13)
         and then Near (Long_Float (M.Mean), Long_Float (V.Mean), 1.0e-13),
         "summary means");
      Check
        (Near (Long_Float (M.Std_Dev), Long_Float (V.Std_Dev), 1.0e-13),
         "merged deviation");
      --  Given an invalid row, when statistics run, then failures are
      --  counted separately and the successful row still has its value.
      declare
         Bad_X        : aliased K.Values := [0.0, 1.0];
         Out_V        : K.Values (Bad_X'Range);
         Codes        : K.Statuses (Bad_X'Range);
         Empty        : aliased K.Values := [1 .. 0 => 0.0];
         Empty_Out    : K.Values (Empty'Range);
         Empty_Status : K.Statuses (Empty'Range);
      begin
         Check
           (K.Call_Batch
              (Id, [X'Unchecked_Access, X'Unchecked_Access], Got, Status)
            /= 0,
            "wrong input count");
         Check
           (K.Call_Batch (Id, [Bad_X'Unchecked_Access], Got, Status) /= 0,
            "wrong column length");
         Check
           (K.Call_Batch
              (Id, [Empty'Unchecked_Access], Empty_Out, Empty_Status)
            = 0,
            "empty batch");
         Check (K.Initialize_Summary (Sum) = 0, "reset summary");
         Check
           (K.Call_Batch_Stats
              (Id, 0, [Bad_X'Unchecked_Access], Out_V, Codes, Whole)
            = 0,
            "batch with pole");
         Check (Codes (1) /= 0 and then Codes (2) = 0, "per-row status");
         Check
           (K.Read_Summary (Sum, V) = 0
            and then V.Count = 1
            and then V.Failed = 1
            and then V.Mean = Out_V (2),
            "failed row excluded from summary");
         Whole.Total := System.Null_Address;
         Check
           (K.Call_Batch_Stats
              (Id, 0, [Bad_X'Unchecked_Access], Out_V, Codes, Whole)
            = 0,
            "optional summary");
         Whole.Struct_Size := 0;
         Check
           (K.Call_Batch_Stats
              (Id, 0, [Bad_X'Unchecked_Access], Out_V, Codes, Whole)
            /= 0,
            "bad stats call size");
      end;
      Part_2.Struct_Size := 0;
      Check (K.Bulk_Stats_Merge (Part_1, Part_2) /= 0, "bad stats size");
   end Bulk_Replay;
begin
   --  Given generated oracle data, when the new APIs run, then values,
   --  errors and uncertainty agree within the bounds stored with the data.
   Check (not B.Bessel_Yn (1, -1.0).Ok, "Y negative argument");
   Check (not B.Bessel_Kn (1, 0.0).Ok, "K pole");
   Check (not E.Hyp1f1 (1.0, 0.0, 1.0).Ok, "Kummer invalid b");
   Check (not E.Erf_Complex (Num ("nan"), 0.0).Ok, "complex nonfinite");
   Polylog_Replay;
   Complex_Replay;
   Kummer_Replay ("tests/data/hyp1f1/hyp1f1.tsv");
   Kummer_Replay ("tests/data/hyp1f1/forms.tsv");
   for Count of Kummer_Counts loop
      Check (Count > 100, "each Kummer form replayed");
   end loop;
   Measured_Replay;
   Bulk_Replay;
   Check (not B.Bessel_Jn (Integer'First, 1.0).Ok, "order range error");
end Language_Gaps_Tests;
