--  The gamma function, ln |Gamma| and the sign of Gamma (Rust module gamma),
--  with the internal helpers that beta and gamma_ratio use. Ada port.

generic
   type Real is digits <>;
package Ricemath_Special.Gamma with
    SPARK_Mode => Off
    --  SPARK_Mode Off: float arithmetic and math functions on a generic type.
is

   package R is new Ricemath_Special.Results (Real);

   type Coefficients is array (Positive range <>) of Long_Float;

   XS : constant Real := 10.0;
   --  From here up the Stirling series is used.

   function Value (Y : Real) return R.Result;
   --  Y when finite, else No_Value (an overflow).

   function Check_Positive (Name : String; V : Real) return Boolean;
   --  True when V is finite and above 0 (test and sibling access).

   function Bad_Positive (Name : String) return R.Result;
   --  Invalid_Input Name: must be finite and greater than 0.

   function Gamma_Limit return Real;
   --  172 for 53 digits of mantissa, else 36.

   function Is_Pole (X : Real) return Boolean;
   --  True at 0 and the negative integers.

   function Sin_Pi (X : Real) return Real;
   function Cos_Pi (X : Real) return Real;
   --  sin(pi x) and cos(pi x) with exact zeros. Dimensionless.

   function Poly (C : Coefficients; X : Real) return Real;
   --  C(1) + C(2) x + ... by Horner.

   function Ln_1p (X : Real) return Real;
   --  ln(1 + x), accurate for a small x.

   function Stirling_Series (X : Real) return Real;
   --  S(x) = ln Gamma(x) - (x - 1/2) ln x + x - ln sqrt(2 pi), x >= XS.

   function Shift (X : Real) return Natural;
   --  The smallest n with x + n >= XS (x > 0; 0 when x >= XS).

   function Ln_Gamma_1p (A : Real) return Real;
   --  ln Gamma(1 + a) for a > -1/4.

   function Ln_Gamma_Difference (Y, N : Real) return Real;
   --  ln Gamma(y + n) - ln Gamma(y) for y >= XS and n > -y.

   function Gamma_Core (X : Real) return Real;
   --  Gamma at a finite argument that is not a pole; may be infinite.

   function Ln_Gamma_Core (X : Real) return Real;
   --  ln |Gamma(x)| at a finite argument that is not a pole.

   function Gamma (X : Real) return R.Result;
   --  Gamma(x). Units: x and the result have no unit.
   --  Errors: Invalid_Input "x" for NaN or infinity; No_Value for a pole
   --  or an overflow.

   function Ln_Gamma (X : Real) return R.Result;
   --  ln |Gamma(x)|. Units: none. Errors: as Gamma.

   function Gamma_Sign (X : Real) return R.Result;
   --  The sign of Gamma(x): 1 or -1. Units: none.
   --  Errors: Invalid_Input "x" for NaN or infinity; No_Value for a pole.

end Ricemath_Special.Gamma;
