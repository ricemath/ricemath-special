with Ricemath_Special.Erf;

generic
   type Real is digits <>;
package Ricemath_Special.Erfcx with SPARK_Mode => Off is
   --  Float arithmetic and elementary functions use the generic real type.
   package E is new Ricemath_Special.Erf (Real);
   package R renames E.R;
   function Erfcx (X : Real) return R.Result;
   --  exp(x*x) erfc(x). Units: dimensionless.
   --  Errors: Invalid_Input x for nonfinite input; No_Value on overflow;
   --  No_Convergence if the continued fraction needs over 5000 terms.
   function Dawson (X : Real) return R.Result;
   --  exp(-x*x) integral from 0 to x of exp(t*t) dt. No units.
   --  Errors: Invalid_Input x for nonfinite input.
   function Erfi (X : Real) return R.Result;
   --  2 exp(x*x) Dawson(x) / sqrt(pi). Units: dimensionless.
   --  Errors: Invalid_Input x for nonfinite input; No_Value on overflow.
   function Ln_Erfc (X : Real) return R.Result;
   --  ln(erfc(x)) using the scaled tail. Units: dimensionless.
   --  Errors: Invalid_Input x for NaN or -infinity; No_Value for +infinity
   --  or overflow; No_Convergence for the continued fraction.
   function Normal_Cdf (X : Real) return R.Result;
   --  Phi(x) = erfc(-x/sqrt(2))/2. Units: dimensionless.
   --  Errors: Invalid_Input x for nonfinite input; No_Convergence.
   function Ln_Normal_Cdf (X : Real) return R.Result;
   --  ln(Phi(x)) = ln_erfc(-x/sqrt(2)) - ln(2). No units.
   --  Errors: Invalid_Input x for nonfinite input; No_Value on overflow;
   --  No_Convergence for the continued fraction.
end Ricemath_Special.Erfcx;
