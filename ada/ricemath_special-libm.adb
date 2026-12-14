--  Origin: FreeBSD msun e_exp.c, e_log.c, s_expm1.c, s_log1p.c, through the
--  Rust libm crate 0.2.16.
--  Copyright (C) 1993, 2004 by Sun Microsystems, Inc. All rights reserved.
--  Permission to use, copy, modify, and distribute this software is freely
--  granted, provided that this notice is preserved.

with Interfaces;
with Ada.Unchecked_Conversion;

package body Ricemath_Special.Libm
  with SPARK_Mode => Off
is

   use Interfaces;

   function To_Bits is new Ada.Unchecked_Conversion (Long_Float, Unsigned_64);
   function From_Bits is new
     Ada.Unchecked_Conversion (Unsigned_64, Long_Float);

   function High (X : Long_Float) return Unsigned_32
   is (Unsigned_32 (Shift_Right (To_Bits (X), 32)));

   function Is_NaN (X : Long_Float) return Boolean
   is (X /= X);

   Inf         : constant Long_Float := From_Bits (16#7FF0_0000_0000_0000#);
   NaN         : constant Long_Float := From_Bits (16#FFF8_0000_0000_0000#);
   --  The default NaN of the x86 SSE unit, as the Rust code gives it.
   X1p1023     : constant Long_Float := From_Bits (16#7FE0_0000_0000_0000#);
   X1p_1022_53 : constant Long_Float := From_Bits (16#0360_0000_0000_0000#);
   --  2 ** (-1022 + 53)

   Ln2_Hi  : constant Long_Float := 6.93147180369123816490e-01;
   Ln2_Lo  : constant Long_Float := 1.90821492927058770002e-10;
   Inv_Ln2 : constant Long_Float := 1.44269504088896338700e+00;

   Lg1 : constant Long_Float := 6.666666666666735130e-01;
   Lg2 : constant Long_Float := 3.999999999940941908e-01;
   Lg3 : constant Long_Float := 2.857142874366239149e-01;
   Lg4 : constant Long_Float := 2.222219843214978396e-01;
   Lg5 : constant Long_Float := 1.818357216161805012e-01;
   Lg6 : constant Long_Float := 1.531383769920937332e-01;
   Lg7 : constant Long_Float := 1.479819860511658591e-01;

   function Two_Pow (K : Integer) return Long_Float
   is (From_Bits (Shift_Left (Unsigned_64 (1023 + K), 52)));
   --  2 ** K for K in -1022 .. 1023.

   function Trunc_Int (X : Long_Float) return Integer
   is (Integer (Long_Float'Truncation (X)));
   --  Same as the Rust cast `as i32` for the values used here.

   function Scalbn (X : Long_Float; N : Integer) return Long_Float is
      Y : Long_Float := X;
      K : Integer := N;
   begin
      if K > 1023 then
         Y := Y * X1p1023;
         K := K - 1023;
         if K > 1023 then
            Y := Y * X1p1023;
            K := Integer'Min (K - 1023, 1023);
         end if;
      elsif K < -1022 then
         Y := Y * X1p_1022_53;
         K := K + 1022 - 53;
         if K < -1022 then
            Y := Y * X1p_1022_53;
            K := Integer'Max (K + 1022 - 53, -1022);
         end if;
      end if;
      return Y * Two_Pow (K);
   end Scalbn;

   function Exp (X : Long_Float) return Long_Float is
      P1               : constant Long_Float := 1.66666666666666019037e-01;
      P2               : constant Long_Float := -2.77777777770155933842e-03;
      P3               : constant Long_Float := 6.61375632143793436117e-05;
      P4               : constant Long_Float := -1.65339022054652515390e-06;
      P5               : constant Long_Float := 4.13813679705723846039e-08;
      V                : Long_Float := X;
      Hi, Lo, C, Y, XX : Long_Float;
      K                : Integer;
      Neg              : constant Boolean := (To_Bits (X) / 2**63) = 1;
      HX               : constant Unsigned_32 := High (X) and 16#7FFF_FFFF#;
   begin
      if HX >= 16#4086_232B# then
         if Is_NaN (X) then
            return X;
         elsif X > 709.782712893383973096 then
            return X * X1p1023;
         elsif X < -745.13321910194110842 then
            return 0.0;
         end if;
      end if;
      if HX > 16#3FD6_2E42# then
         if HX >= 16#3FF0_A2B2# then
            K := Trunc_Int (Inv_Ln2 * X + (if Neg then -0.5 else 0.5));
         else
            K := (if Neg then -1 else 1);
         end if;
         Hi := V - Long_Float (K) * Ln2_Hi;
         Lo := Long_Float (K) * Ln2_Lo;
         V := Hi - Lo;
      elsif HX > 16#3E30_0000# then
         K := 0;
         Hi := V;
         Lo := 0.0;
      else
         return 1.0 + V;
      end if;
      XX := V * V;
      C := V - XX * (P1 + XX * (P2 + XX * (P3 + XX * (P4 + XX * P5))));
      Y := 1.0 + (V * C / (2.0 - C) - Lo + Hi);
      return (if K = 0 then Y else Scalbn (Y, K));
   end Exp;

   procedure Reduce_Log (F : Long_Float; S, Hfsq, R : out Long_Float) is
      Z, W, T1, T2 : Long_Float;
   begin
      Hfsq := 0.5 * F * F;
      S := F / (2.0 + F);
      Z := S * S;
      W := Z * Z;
      T1 := W * (Lg2 + W * (Lg4 + W * Lg6));
      T2 := Z * (Lg1 + W * (Lg3 + W * (Lg5 + W * Lg7)));
      R := T2 + T1;
   end Reduce_Log;

   function Log (X : Long_Float) return Long_Float is
      V                 : Long_Float := X;
      UI                : Unsigned_64 := To_Bits (X);
      HX                : Unsigned_32 := Unsigned_32 (Shift_Right (UI, 32));
      K                 : Integer := 0;
      F, S, Hfsq, R, DK : Long_Float;
   begin
      if HX < 16#0010_0000# or else Shift_Right (HX, 31) /= 0 then
         if Shift_Left (UI, 1) = 0 then
            return -Inf;
         end if;
         if Shift_Right (HX, 31) /= 0 then
            return NaN;
         end if;
         K := K - 54;
         V := V * From_Bits (16#4350_0000_0000_0000#);
         UI := To_Bits (V);
         HX := Unsigned_32 (Shift_Right (UI, 32));
      elsif HX >= 16#7FF0_0000# then
         return X;
      elsif HX = 16#3FF0_0000# and then Shift_Left (UI, 32) = 0 then
         return 0.0;
      end if;
      HX := HX + (16#3FF0_0000# - 16#3FE6_A09E#);
      K := K + Integer (Shift_Right (HX, 20)) - 16#3FF#;
      HX := (HX and 16#000F_FFFF#) + 16#3FE6_A09E#;
      UI := Shift_Left (Unsigned_64 (HX), 32) or (UI and 16#FFFF_FFFF#);
      F := From_Bits (UI) - 1.0;
      Reduce_Log (F, S, Hfsq, R);
      DK := Long_Float (K);
      return S * (Hfsq + R) + DK * Ln2_Lo - Hfsq + F + DK * Ln2_Hi;
   end Log;

   function Exp_M1 (X : Long_Float) return Long_Float is
      O_Threshold                             : constant Long_Float :=
        7.09782712893383973096e+02;
      Q1                                      : constant Long_Float :=
        -3.33333333333331316428e-02;
      Q2                                      : constant Long_Float :=
        1.58730158725481460165e-03;
      Q3                                      : constant Long_Float :=
        -7.93650757867487942473e-05;
      Q4                                      : constant Long_Float :=
        4.00821782732936239552e-06;
      Q5                                      : constant Long_Float :=
        -2.01099218183624371326e-07;
      V                                       : Long_Float := X;
      HX                                      : constant Unsigned_32 :=
        High (X) and 16#7FFF_FFFF#;
      Neg                                     : constant Boolean :=
        (To_Bits (X) / 2**63) = 1;
      Hi, Lo, C, T, Y, E, Hfx, Hxs, R1, Twopk : Long_Float;
      K                                       : Integer;
   begin
      if HX >= 16#4043_687A# then
         if Is_NaN (X) then
            return X;
         elsif Neg then
            return -1.0;
         elsif X > O_Threshold then
            return X * X1p1023;
         end if;
      end if;
      if HX > 16#3FD6_2E42# then
         if HX < 16#3FF0_A2B2# then
            if not Neg then
               Hi := V - Ln2_Hi;
               Lo := Ln2_Lo;
               K := 1;
            else
               Hi := V + Ln2_Hi;
               Lo := -Ln2_Lo;
               K := -1;
            end if;
         else
            K := Trunc_Int (Inv_Ln2 * V + (if Neg then -0.5 else 0.5));
            T := Long_Float (K);
            Hi := V - T * Ln2_Hi;
            Lo := T * Ln2_Lo;
         end if;
         V := Hi - Lo;
         C := (Hi - V) - Lo;
      elsif HX < 16#3C90_0000# then
         return X;
      else
         C := 0.0;
         K := 0;
      end if;
      Hfx := 0.5 * V;
      Hxs := V * Hfx;
      R1 := 1.0 + Hxs * (Q1 + Hxs * (Q2 + Hxs * (Q3 + Hxs * (Q4 + Hxs * Q5))));
      T := 3.0 - R1 * Hfx;
      E := Hxs * ((R1 - T) / (6.0 - V * T));
      if K = 0 then
         return V - (V * E - Hxs);
      end if;
      E := V * (E - C) - C;
      E := E - Hxs;
      if K = -1 then
         return 0.5 * (V - E) - 0.5;
      elsif K = 1 then
         if V < -0.25 then
            return -2.0 * (E - (V + 0.5));
         end if;
         return 1.0 + 2.0 * (V - E);
      end if;
      if K < 0 or else K > 56 then
         Y := V - E + 1.0;
         if K = 1024 then
            Y := Y * 2.0 * X1p1023;
         else
            Y := Y * From_Bits (Shift_Left (Unsigned_64 (16#3FF# + K), 52));
         end if;
         return Y - 1.0;
      end if;
      Twopk := From_Bits (Shift_Left (Unsigned_64 (16#3FF# + K), 52));
      declare
         Uf : constant Long_Float :=
           From_Bits (Shift_Left (Unsigned_64 (16#3FF# - K), 52));
      begin
         if K < 20 then
            Y := (V - E + (1.0 - Uf)) * Twopk;
         else
            Y := (V - (E + Uf) + 1.0) * Twopk;
         end if;
      end;
      return Y;
   end Exp_M1;

   function Log_1P (X : Long_Float) return Long_Float is
      UI             : Unsigned_64 := To_Bits (X);
      HX             : constant Unsigned_32 :=
        Unsigned_32 (Shift_Right (UI, 32));
      HU             : Unsigned_32;
      K              : Integer := 1;
      F              : Long_Float := 0.0;
      C              : Long_Float := 0.0;
      S, Hfsq, R, DK : Long_Float;
   begin
      if HX < 16#3FDA_827A# or else Shift_Right (HX, 31) > 0 then
         if HX >= 16#BFF0_0000# then
            if X = -1.0 then
               return -Inf;
            end if;
            return NaN;
         end if;
         if Shift_Left (HX, 1) < Shift_Left (16#3CA0_0000#, 1) then
            return X;
         end if;
         if HX <= 16#BFD2_BEC4# then
            K := 0;
            C := 0.0;
            F := X;
         end if;
      elsif HX >= 16#7FF0_0000# then
         return X;
      end if;
      if K > 0 then
         UI := To_Bits (1.0 + X);
         HU := Unsigned_32 (Shift_Right (UI, 32));
         HU := HU + (16#3FF0_0000# - 16#3FE6_A09E#);
         K := Integer (Shift_Right (HU, 20)) - 16#3FF#;
         if K < 54 then
            if K >= 2 then
               C := 1.0 - (From_Bits (UI) - X);
            else
               C := X - (From_Bits (UI) - 1.0);
            end if;
            C := C / From_Bits (UI);
         else
            C := 0.0;
         end if;
         HU := (HU and 16#000F_FFFF#) + 16#3FE6_A09E#;
         UI := Shift_Left (Unsigned_64 (HU), 32) or (UI and 16#FFFF_FFFF#);
         F := From_Bits (UI) - 1.0;
      end if;
      Reduce_Log (F, S, Hfsq, R);
      DK := Long_Float (K);
      return S * (Hfsq + R) + (DK * Ln2_Lo + C) - Hfsq + F + DK * Ln2_Hi;
   end Log_1P;

end Ricemath_Special.Libm;
