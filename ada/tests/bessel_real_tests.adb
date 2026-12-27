with AUnit.Assertions;
with Ada.Strings.Unbounded;
with Ada.Numerics.Long_Elementary_Functions;
with Fixture_Reader;
with Ricemath_Special.Bessel_Real;
with Ricemath_Special.Bessel_Zeros;

procedure Bessel_Real_Tests with SPARK_Mode => Off is
   --  Float arithmetic is tested, not proved.
   use Fixture_Reader;
   use type Ricemath_Special.Error_Kind;
   use Ada.Strings.Unbounded;
   use Ada.Numerics.Long_Elementary_Functions;

   package B64 is new Ricemath_Special.Bessel_Real (Long_Float);
   package B32 is new Ricemath_Special.Bessel_Real (Float);
   package Z64 is new Ricemath_Special.Bessel_Zeros (Long_Float);
   package Z32 is new Ricemath_Special.Bessel_Zeros (Float);

   Eps : constant Long_Float := 2.0 ** (-52);

   function Near (Y, O, Bound : Long_Float) return Boolean
   is (abs (Y - O) <= Bound * abs O or else abs (Y - O) <= 1.0e-15);

   function Is_Whole (Nu : Long_Float) return Boolean
   is (abs (Long_Float'Rounding (Nu) - Nu) < 1.0e-12);

   --  The region that docs/expansion/bessel-real-order-rs.md lists as
   --  supported for J and Y of non-whole nu.
   function Listed_Supported (Nu, X : Long_Float) return Boolean
   is (Is_Whole (Nu)
       or else (abs (Long_Float'Rounding (Nu) - Nu) >= 0.25
                and then X <= 1.5 * Sqrt (abs Nu + 1.0)));

   function JY_Bound (Nu, X : Long_Float) return Long_Float
   is (if Is_Whole (Nu) then 1.0e-14
       elsif abs Nu >= 1.0 and then X >= 0.5 * abs Nu
         and then X <= 2.0 * abs Nu
       then 1.0e-13
       else 10.0 * Eps);

   function IK_Bound (Nu, X : Long_Float) return Long_Float
   is (if abs Nu >= 1.0 and then X >= 0.5 * abs Nu and then X <= 2.0 * abs Nu
       then 1.0e-13 else 5.0e-15);

   Bad   : Natural := 0;
   Rows  : Natural := 0;
   Oks   : Natural := 0;
   First : Unbounded_String;

   procedure Note (Text : String) is
   begin
      Bad := Bad + 1;
      if Length (First) < 400 then
         Append (First, Text & "; ");
      end if;
   end Note;

   procedure Check_Value
     (What : String; Nu, X : Long_Float; Got : B64.R.Result;
      Field : String; Bound : Long_Float)
   is
   begin
      if Is_Absent (Field) then
         return;
      end if;
      if not Got.Ok then
         Note (What & " nu " & Nu'Image & " x " & X'Image & " error");
      elsif Near (Got.Value, Num (Field), Bound) then
         Oks := Oks + 1;
      else
         Note (What & " nu " & Nu'Image & " x " & X'Image & " differs");
      end if;
   end Check_Value;

   procedure Replay_JY (Data : Table) is
      CF : constant Natural := Col (Data, "function");
   begin
      for Row of Data.Rows loop
         if To_String (Row (CF)) = "bessel_j_nu" then
            declare
               Nu : constant Long_Float := Num (To_String (Row (2)));
               X  : constant Long_Float := Num (To_String (Row (3)));
               B  : constant Long_Float := JY_Bound (Nu, X);
               J  : constant B64.R.Result := B64.Bessel_J_Nu (Nu, X);
               Y  : constant B64.R.Result := B64.Bessel_Y_Nu (Nu, X);
               Pr : B64.JY_Pair;
               St : B64.R.Result;
            begin
               Rows := Rows + 1;
               B64.Bessel_JY_Nu (Nu, X, Pr, St);
               for K in 1 .. 2 loop
                  declare
                     Got   : constant B64.R.Result := (if K = 1 then J else Y);
                     Field : constant String := To_String (Row (3 + K));
                  begin
                     if Is_Absent (Field) then
                        null;
                     elsif not Got.Ok then
                        --  A refusal must say "not supported" and lie
                        --  outside the listed region.
                        if Listed_Supported (Nu, X)
                          or else Got.Failure.Kind /= Ricemath_Special.No_Value
                        then
                           Note ("jy nu " & Nu'Image & " x " & X'Image
                                 & " refused");
                        end if;
                     else
                        Check_Value ("jy", Nu, X, Got, Field, B);
                        if St.Ok
                          and then (if K = 1 then Pr.J else Pr.Y) /= Got.Value
                        then
                           Note ("pair differs from single");
                        end if;
                     end if;
                  end;
               end loop;
            end;
         end if;
      end loop;
   end Replay_JY;

   procedure Replay_IK (Data : Table) is
      CF : constant Natural := Col (Data, "function");
   begin
      for Row of Data.Rows loop
         if To_String (Row (CF)) = "bessel_i_nu" then
            declare
               Nu : constant Long_Float := Num (To_String (Row (2)));
               X  : constant Long_Float := Num (To_String (Row (3)));
               B  : constant Long_Float := IK_Bound (Nu, X);
            begin
               Rows := Rows + 1;
               Check_Value ("i", Nu, X, B64.Bessel_I_Nu (Nu, X),
                            To_String (Row (4)), B);
               Check_Value ("k", Nu, X, B64.Bessel_K_Nu (Nu, X),
                            To_String (Row (5)), B);
               Check_Value ("is", Nu, X, B64.Bessel_I_Nu_Scaled (Nu, X),
                            To_String (Row (6)), B);
               Check_Value ("ks", Nu, X, B64.Bessel_K_Nu_Scaled (Nu, X),
                            To_String (Row (7)), B);
            end;
         end if;
      end loop;
   end Replay_IK;

   procedure Replay_Zeros (Data : Table) is
      CF : constant Natural := Col (Data, "function");
   begin
      for Row of Data.Rows loop
         declare
            Name : constant String := To_String (Row (CF));
            N    : constant Natural := Natural (Num (To_String (Row (2))));
            K    : constant Natural := Natural (Num (To_String (Row (3))));
            O    : constant Long_Float := Num (To_String (Row (4)));
            Got  : constant Z64.R.Result :=
              (if Name in "bessel_j_zero" | "bessel_j_zeros"
               then Z64.Bessel_J_Zero (N, K)
               elsif Name = "bessel_y_zero" then Z64.Bessel_Y_Zero (N, K)
               else Z64.Bessel_J_Prime_Zero (N, K));
         begin
            Rows := Rows + 1;
            if not Got.Ok then
               Note (Name & " n" & N'Image & " k" & K'Image & " error");
            elsif abs (Got.Value - O) > 4.0 * (Long_Float'Succ (O) - O) then
               Note (Name & " n" & N'Image & " k" & K'Image & " differs");
            end if;
         end;
      end loop;
   end Replay_Zeros;

   JY    : constant Read_Result :=
     Read ("tests/data/bessel_real/jy.tsv");
   IK    : constant Read_Result :=
     Read ("tests/data/bessel_real/ik.tsv");
   Zeros : constant Read_Result :=
     Read ("tests/data/bessel_zeros/zeros.tsv");
begin
   AUnit.Assertions.Assert (JY.Ok and IK.Ok and Zeros.Ok, "files readable");
   --  Given the J and Y reference file, when replayed, all values agree.
   Replay_JY (JY.Data);
   AUnit.Assertions.Assert (Rows > 150, "jy rows" & Rows'Image);
   AUnit.Assertions.Assert (Oks > 400, "jy values" & Oks'Image);
   AUnit.Assertions.Assert (Bad = 0, "jy replay: " & To_String (First));
   --  Given the I and K reference file, when replayed, all values agree.
   Rows := 0;
   Replay_IK (IK.Data);
   AUnit.Assertions.Assert (Rows > 150, "ik rows" & Rows'Image);
   AUnit.Assertions.Assert (Bad = 0, "ik replay: " & To_String (First));
   --  Given the zeros reference file, when replayed, then 4 ulp agree.
   Rows := 0;
   Replay_Zeros (Zeros.Data);
   AUnit.Assertions.Assert (Rows >= 2400, "zero rows" & Rows'Image);
   AUnit.Assertions.Assert (Bad = 0, "zeros replay: " & To_String (First));

   --  Given an invalid input, when a function is called, then it fails.
   AUnit.Assertions.Assert (not B64.Bessel_J_Nu (201.0, 1.0).Ok, "j nu");
   AUnit.Assertions.Assert (not B64.Bessel_Y_Nu (0.5, -1.0).Ok, "y x");
   AUnit.Assertions.Assert
     (not B64.Bessel_I_Nu (Num ("nan"), 1.0).Ok, "i nan");
   AUnit.Assertions.Assert (not B64.Bessel_K_Nu (0.5, 100_001.0).Ok, "k x");
   AUnit.Assertions.Assert
     (not B64.Bessel_I_Nu_Scaled (0.5, Num ("inf")).Ok, "is inf");
   AUnit.Assertions.Assert
     (not B64.Bessel_K_Nu_Scaled (-201.0, 1.0).Ok, "ks nu");
   AUnit.Assertions.Assert (not B32.Bessel_K_Nu (150.5, 1.0e-10).Ok, "k f32");
   declare
      Jy : B64.JY_Pair;
      Ik : B64.IK_Pair;
      St : B64.R.Result;
   begin
      B64.Bessel_JY_Nu (0.5, -1.0, Jy, St);
      AUnit.Assertions.Assert (not St.Ok, "jy x");
      B64.Bessel_IK_Nu (300.0, 1.0, Ik, St);
      AUnit.Assertions.Assert (not St.Ok, "ik nu");
      B64.Bessel_JY_Nu (0.5, 1.0, Jy, St);
      AUnit.Assertions.Assert
        (St.Ok and then Near (Jy.J, 0.671_396_707_141_803_1, 2.2e-15),
         "jy spot value");
   end;
   AUnit.Assertions.Assert (not Z64.Bessel_J_Zero (101, 1).Ok, "zero n");
   AUnit.Assertions.Assert (not Z64.Bessel_Y_Zero (0, 1001).Ok, "zero k");
   AUnit.Assertions.Assert
     (not Z32.Bessel_J_Prime_Zero (0, 0).Ok, "zero k0");
   declare
      Big : Z64.Real_Array (1 .. 1001);
      Few : Z64.Real_Array (1 .. 3);
      St  : Z64.R.Result;
   begin
      Z64.Bessel_J_Zeros (0, Big, St);
      AUnit.Assertions.Assert (not St.Ok, "too many zeros");
      Z64.Bessel_J_Zeros (101, Few, St);
      AUnit.Assertions.Assert (not St.Ok, "zeros n");
      Z64.Bessel_J_Zeros (0, Few, St);
      AUnit.Assertions.Assert
        (St.Ok and then Near (Few (3), 8.653_727_912_911_012, 4.0 * Eps),
         "third zero of J0");
   end;
end Bessel_Real_Tests;
