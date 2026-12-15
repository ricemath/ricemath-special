with Ada.Numerics;
with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Special.Gamma
  with SPARK_Mode => Off
is

   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);

   Pi : constant Real := Real (Ada.Numerics.Pi);

   --  The method constants of src/generated/consts.rs, each as a Long_Float.
   Ln_Sqrt_2pi : constant Long_Float := 0.918_938_533_204_672_8;
   Sqrt_2pi    : constant Long_Float := 2.506_628_274_631_000_7;
   Ln_Pi       : constant Long_Float := 1.144_729_885_849_400_2;
   Euler_Gamma : constant Long_Float := 0.577_215_664_901_532_9;

   Stirling : constant Coefficients :=
     [0.083_333_333_333_333_33,
      -0.002_777_777_777_777_778,
      0.000_793_650_793_650_793_7,
      -0.000_595_238_095_238_095_3,
      0.000_841_750_841_750_841_7,
      -0.001_917_526_917_526_917_6,
      0.006_410_256_410_256_41,
      -0.029_550_653_594_771_242];

   Ln_Gamma_1p_Series : constant Coefficients :=
     [0.822_467_033_424_113_2,
      -0.400_685_634_386_531_43,
      0.270_580_808_427_784_54,
      -0.207_385_551_028_673_98,
      0.169_557_176_997_408_2,
      -0.144_049_896_768_846_1,
      0.125_509_669_524_743_04,
      -0.111_334_265_869_564_69,
      0.100_099_457_512_781_8,
      -0.090_954_017_145_829_04,
      0.083_353_840_546_109,
      -0.076_932_516_411_352_2,
      0.071_432_946_295_361_33,
      -0.066_668_705_882_420_46,
      0.062_500_955_141_213_04,
      -0.058_823_978_658_684_585,
      0.055_555_767_627_403_614,
      -0.052_631_679_379_616_66,
      0.050_000_047_698_101_69,
      -0.047_619_070_330_142_226,
      0.045_454_556_293_204_67,
      -0.043_478_266_053_040_26,
      0.041_666_669_150_341_21,
      -0.040_000_001_192_140_14,
      0.038_461_539_034_675_18,
      -0.037_037_037_312_989_324,
      0.035_714_285_847_333_355,
      -0.034_482_758_684_919_304,
      0.033_333_333_364_377_58];
   --  Entry k is the coefficient of a**(k+1).

   function Infinity return Real;
   --  Positive infinity, made at run time.

   function Infinity return Real is
      Big : Real := Real'Last;
   begin
      Big := Big * 2.0;
      return Big;
   end Infinity;

   function Value (Y : Real) return R.Result is
   begin
      if abs Y <= Real'Last then
         return R.Success (Y);
      end if;
      return
        R.Fail
          (No_Value_Error ("the result is not a finite value of the type"));
   end Value;

   function Check_Positive (Name : String; V : Real) return Boolean is
      pragma Unreferenced (Name);
   begin
      return abs V <= Real'Last and then V > 0.0;
   end Check_Positive;

   function Bad_Positive (Name : String) return R.Result
   is (R.Fail
         (Invalid_Input_Error (Name, "must be finite and greater than 0")));

   function Gamma_Limit return Real
   is (if Real'Machine_Mantissa = 53 then 172.0 else 36.0);

   function Is_Pole (X : Real) return Boolean
   is (X <= 0.0 and then Real'Floor (X) = X);

   function Sin_Pi (X : Real) return Real is
      Q : Real := X - 2.0 * Real'Rounding (X * 0.5);
   begin
      if Q > 0.5 then
         Q := 1.0 - Q;
      elsif Q < -0.5 then
         Q := -1.0 - Q;
      end if;
      return Math.Sin (Pi * Q);
   end Sin_Pi;

   function Cos_Pi (X : Real) return Real is
      Q : constant Real := abs (X - 2.0 * Real'Rounding (X * 0.5));
   begin
      return Math.Sin (Pi * (0.5 - Q));
   end Cos_Pi;

   function Poly (C : Coefficients; X : Real) return Real is
      Acc : Real := 0.0;
   begin
      for I in reverse C'Range loop
         Acc := Acc * X + Real (C (I));
      end loop;
      return Acc;
   end Poly;

   function Ln_1p (X : Real) return Real is
      U : constant Real := 1.0 + X;
   begin
      --  The Goldberg form: the rounding of 1 + x cancels in the quotient.
      return (if U = 1.0 then X else Math.Log (U) * (X / (U - 1.0)));
   end Ln_1p;

   function Stirling_Series (X : Real) return Real
   is (Poly (Stirling, 1.0 / (X * X)) / X);

   function Stirling_Gamma (X : Real) return Real;
   --  Gamma(x) for x >= XS, in parts that stay in range.

   function Stirling_Gamma (X : Real) return Real is
      H : constant Real := Math."**" (X, (X - 0.5) * 0.5);
   begin
      return
        H
        * Math.Exp (-X)
        * H
        * Real (Sqrt_2pi)
        * Math.Exp (Stirling_Series (X));
   end Stirling_Gamma;

   function Shift (X : Real) return Natural is
   begin
      if X >= XS then
         return 0;
      end if;
      return Natural (Real'Ceiling (XS - X));
   end Shift;

   function Ln_Gamma_1p_Small (A : Real) return Real is
     (A * (-Real (Euler_Gamma) + A * Poly (Ln_Gamma_1p_Series, A)));

   function Gamma_Pos (X : Real) return Real;
   function Ln_Gamma_Pos (X : Real) return Real;
   --  The parts of Gamma_Core and Ln_Gamma_Core for x > 0.
   --  They break the reflection recursion of the Rust code.

   function Ln_Gamma_1p (A : Real) return Real is
   begin
      if abs A <= 0.25 then
         return Ln_Gamma_1p_Small (A);
      end if;
      return Ln_Gamma_Pos (1.0 + A);
   end Ln_Gamma_1p;

   function Ln_Gamma_Difference (Y, N : Real) return Real is
      W : constant Real := Y + N;
   begin
      return
        (Y - 0.5)
        * Ln_1p (N / Y)
        + N * (Math.Log (W) - 1.0)
        + Stirling_Series (W)
        - Stirling_Series (Y);
   end Ln_Gamma_Difference;

   function Gamma_Pos (X : Real) return Real is
      Limit : constant Real := Gamma_Limit;
   begin
      if X >= Limit then
         return Infinity;
      end if;
      if X >= XS then
         return Stirling_Gamma (X);
      end if;
      declare
         N : constant Natural := Shift (X);
         P : Real := X;
      begin
         for I in 1 .. N - 1 loop
            P := P * (X + Real (I));
         end loop;
         return Stirling_Gamma (X + Real (N)) / P;
      end;
   end Gamma_Pos;

   function Gamma_Core (X : Real) return Real is
      Limit : constant Real := Gamma_Limit;
   begin
      if X > 0.0 then
         return Gamma_Pos (X);
      end if;
      declare
         Y : constant Real := 1.0 - X;
         S : constant Real := Sin_Pi (X);
      begin
         if Y < Limit then
            return Pi / (S * Gamma_Pos (Y));
         end if;
         return
           Real'Copy_Sign
             (Math.Exp (Real (Ln_Pi) - Math.Log (abs S) - Ln_Gamma_Pos (Y)),
              S);
      end;
   end Gamma_Core;

   function Ln_Gamma_Pos (X : Real) return Real is
   begin
      if X >= XS then
         declare
            Lx : constant Real := Math.Log (X);
         begin
            return
              X
              * (Lx - 1.0)
              - 0.5 * Lx
              + Real (Ln_Sqrt_2pi)
              + Stirling_Series (X);
         end;
      end if;
      if X < Real'Epsilon then
         return -Math.Log (X) - Real (Euler_Gamma) * X;
      elsif abs (X - 1.0) <= 0.25 then
         return Ln_Gamma_1p_Small (X - 1.0);
      elsif abs (X - 2.0) <= 0.25 then
         return Ln_1p (X - 2.0) + Ln_Gamma_1p_Small (X - 2.0);
      end if;
      return Math.Log (Gamma_Pos (X));
   end Ln_Gamma_Pos;

   function Ln_Gamma_Core (X : Real) return Real is
   begin
      if X > 0.0 then
         return Ln_Gamma_Pos (X);
      end if;
      return
        Real (Ln_Pi) - Math.Log (abs Sin_Pi (X)) - Ln_Gamma_Pos (1.0 - X);
   end Ln_Gamma_Core;

   function Bad_X return R.Result
   is (R.Fail (Invalid_Input_Error ("x", "must be finite")));

   function Pole return R.Result
   is (R.Fail (No_Value_Error ("the argument is a pole of the function")));

   function Gamma (X : Real) return R.Result is
   begin
      if not (abs X <= Real'Last) then
         return Bad_X;
      elsif Is_Pole (X) then
         return Pole;
      end if;
      return Value (Gamma_Core (X));
   end Gamma;

   function Ln_Gamma (X : Real) return R.Result is
   begin
      if not (abs X <= Real'Last) then
         return Bad_X;
      elsif Is_Pole (X) then
         return Pole;
      end if;
      return Value (Ln_Gamma_Core (X));
   end Ln_Gamma;

   function Gamma_Sign (X : Real) return R.Result is
   begin
      if not (abs X <= Real'Last) then
         return Bad_X;
      elsif Is_Pole (X) then
         return Pole;
      end if;
      return
        R.Success (if X > 0.0 or else Sin_Pi (X) > 0.0 then 1.0 else -1.0);
   end Gamma_Sign;

end Ricemath_Special.Gamma;
