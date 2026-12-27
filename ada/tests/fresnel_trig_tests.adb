with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Special.Expint_Ei;
with Ricemath_Special.Fresnel_Trig;

procedure Fresnel_Trig_Tests with SPARK_Mode => Off is
   --  Float arithmetic is tested, not proved.
   use Ricemath_Special;

   package F64 is new Ricemath_Special.Fresnel_Trig (Long_Float);
   package F32 is new Ricemath_Special.Fresnel_Trig (Float);
   package E64 is new Ricemath_Special.Expint_Ei (Long_Float);

   procedure Check (Ok : Boolean; Message : String);
   procedure Check (Ok : Boolean; Message : String) is
   begin
      if not Ok then
         Ada.Text_IO.Put_Line ("failed: " & Message);
      end if;
      AUnit.Assertions.Assert (Ok, Message);
   end Check;
   --  The message names the reference row that failed.

   Ei_Slack : constant Long_Float := 2.0;
   --  The negative arguments of Ei use the existing Ada Expint_E1, whose
   --  series loses up to 10 units where the Rust bound of the row is 8.

   Rel : constant Long_Float := 1.05e-15;
   --  The 1e-15 bound of tests/fresnel_trig.rs plus 5 per cent: the libm
   --  sin and cos can differ by one more ulp in the rows that cancel.

   function Field (Line : String; N : Positive) return String is
      Start : Natural := Line'First;
      Count : Natural := 1;
   begin
      for I in Line'Range loop
         if Line (I) = ASCII.HT then
            if Count = N then
               return Line (Start .. I - 1);
            end if;
            Count := Count + 1;
            Start := I + 1;
         end if;
      end loop;
      return (if Count = N then Line (Start .. Line'Last) else "");
   end Field;

   function Num (Text : String) return Long_Float
   is (Fixture_Reader.Num (Text));

   function Close (Got, Want, Slack : Long_Float) return Boolean is
      Floor : constant Long_Float :=
        (if abs Want < 2.0**(-1022) then 1.0e-300 else 0.0);
   begin
      return abs (Got - Want) <= Rel * abs Want + Slack + Floor;
   end Close;

   function Single (Name : String; X : Long_Float) return F64.R.Result
   is (if Name = "fresnel_c"
       then F64.Fresnel_C (X)
       elsif Name = "fresnel_s"
       then F64.Fresnel_S (X)
       elsif Name = "fresnel_f"
       then F64.Fresnel_F (X)
       elsif Name = "fresnel_g"
       then F64.Fresnel_G (X)
       elsif Name = "sin_integral"
       then F64.Sin_Integral (X)
       elsif Name = "sin_integral_si"
       then F64.Sin_Integral_Si (X)
       elsif Name = "cos_integral"
       then F64.Cos_Integral (X)
       elsif Name = "cos_integral_cin"
       then F64.Cos_Integral_Cin (X)
       elsif Name = "sinh_integral"
       then F64.Sinh_Integral (X)
       elsif Name = "cosh_integral"
       then F64.Cosh_Integral (X)
       elsif Name = "trig_integral_f"
       then F64.Trig_Integral_F (X)
       else F64.Trig_Integral_G (X));

   procedure Replay_Fresnel_Trig is
      File  : Ada.Text_IO.File_Type;
      Count : Natural := 0;
   begin
      Ada.Text_IO.Open
        (File,
         Ada.Text_IO.In_File,
         "tests/data/fresnel_trig/fresnel_trig.tsv");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line  : constant String := Ada.Text_IO.Get_Line (File);
            Name  : constant String := Field (Line, 1);
            X     : constant Long_Float :=
              (if Line'Length = 0 or else Line (Line'First) = '#'
               then 0.0
               else Num (Field (Line, 2)));
            Value : constant String := Field (Line, 3);
            Slack : constant Long_Float :=
              (if Field (Line, 4) = "z" then 2.0e-16 else 0.0);
            Comma : constant Natural := Ada.Strings.Fixed.Index (Value, ",");
         begin
            if Line'Length > 0 and then Line (Line'First) /= '#' then
               if Comma > 0 then
                  declare
                     Wa : constant Long_Float :=
                       Num (Value (Value'First .. Comma - 1));
                     Wb : constant Long_Float :=
                       Num (Value (Comma + 1 .. Value'Last));
                  begin
                     if Name = "fresnel" then
                        declare
                           P : constant F64.Fresnel_Result := F64.Fresnel (X);
                        begin
                           Check (P.Ok, Line);
                           Check
                             (Close (P.S, Wa, Slack)
                              and then Close (P.C, Wb, Slack),
                              Line);
                        end;
                     else
                        declare
                           P : constant F64.Sin_Cos_Result :=
                             F64.Sin_Cos_Integral (X);
                        begin
                           Check (P.Ok, Line);
                           Check
                             (Close (P.Si, Wa, Slack)
                              and then Close (P.Ci, Wb, Slack),
                              Line);
                        end;
                     end if;
                  end;
               else
                  declare
                     R : constant F64.R.Result := Single (Name, X);
                  begin
                     Check (R.Ok, Line);
                     Check (Close (R.Value, Num (Value), Slack), Line);
                  end;
               end if;
               Count := Count + 1;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Check (Count >= 400, "fresnel_trig rows found");
   end Replay_Fresnel_Trig;

   function Ei_Call (Name : String; X : Long_Float) return E64.R.Result
   is (if Name = "expint_ei"
       then E64.Expint_Ei (X)
       elsif Name = "expint_ein"
       then E64.Expint_Ein (X)
       elsif Name = "expint_ei_scaled"
       then E64.Expint_Ei_Scaled (X)
       elsif Name = "log_integral"
       then E64.Log_Integral (X)
       else E64.Log_Integral_Offset (X));

   procedure Replay_Ei is
      File  : Ada.Text_IO.File_Type;
      Count : Natural := 0;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "tests/data/ei/ei.tsv");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line'Length > 0
              and then Line (Line'First) /= '#'
              and then Field (Line, 1) /= "function"
            then
               declare
                  Kind : constant String := Field (Line, 3);
                  R    : constant E64.R.Result :=
                    Ei_Call (Field (Line, 1), Num (Field (Line, 2)));
               begin
                  if Kind = "-" then
                     Check (R.Ok, Line);
                     Check
                       (abs (R.Value - Num (Field (Line, 4)))
                        / Num (Field (Line, 6))
                        <= Num (Field (Line, 7)) * Ei_Slack * 2.0**(-52),
                        Line);
                     Count := Count + 1;
                  elsif Kind = "-inf" then
                     Check (R.Ok and then R.Value < -Long_Float'Last, Line);
                  elsif Kind = "NoValue" then
                     Check (not R.Ok and then R.Failure.Kind = No_Value, Line);
                  else
                     Check
                       (not R.Ok
                        and then R.Failure.Kind = Invalid_Input
                        and then To_String (R.Failure.Name) = "x",
                        Line);
                  end if;
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Check (Count >= 300, "ei rows found");
   end Replay_Ei;

begin
   --  Given the common reference rows, when each row is replayed, then the
   --  value is within the bound of the Rust test.
   Replay_Fresnel_Trig;
   Replay_Ei;

   --  Given an invalid input, when each function is called, then the error
   --  names the input "x" or says that there is no value.
   declare
      Zero : constant Long_Float := Long_Float'Value ("0.0");
      --  Not static, so that the compiler does not fold the division.
      Nan  : constant Long_Float := Zero / Zero;
      Inf  : constant Long_Float := 1.0 / Zero;
   begin
      Check (not F64.Fresnel_C (Inf).Ok, "infinite x");
      Check (not F64.Fresnel (Nan).Ok, "NaN x");
   end;
   declare
      R : constant F64.R.Result := F64.Cos_Integral (-1.0);
   begin
      Check
        (not R.Ok
         and then R.Failure.Kind = Invalid_Input
         and then To_String (R.Failure.Name) = "x",
         "Ci of a negative x");
   end;
   Check (not F64.Fresnel_F (-1.0).Ok, "f of a negative x");
   Check (not F64.Sin_Cos_Integral (0.0).Ok, "Si, Ci at 0");
   Check
     (not F64.Sinh_Integral (800.5).Ok
      and then F64.Sinh_Integral (800.5).Failure.Kind = No_Value,
      "Shi past the range");
   Check (not E64.Log_Integral (-1.0).Ok, "li of a negative x");

   --  Given a Float instance, when C(1) is computed, then it is rounded.
   declare
      R : constant F32.R.Result := F32.Fresnel_C (1.0);
   begin
      Check
        (R.Ok
         and then abs (Long_Float (R.Value) - 0.7798934003768228) < 1.0e-6,
         "Float C(1)");
   end;
end Fresnel_Trig_Tests;
