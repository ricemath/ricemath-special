--  The gamma ratio, Pochhammer symbol and binomial coefficient (Rust module
--  gamma_ratio). Ada port.

with Ricemath_Special.Beta;
with Ricemath_Special.Gamma;

generic
   with package G is new Ricemath_Special.Gamma (<>);
   with package Bf is new Ricemath_Special.Beta (G);
package Ricemath_Special.Gamma_Ratio with
    SPARK_Mode => Off
    --  SPARK_Mode Off: float arithmetic and math functions on a generic type.
is

   subtype Real is G.Real;

   package R renames G.R;

   function Gamma_Ratio (A, X : Real) return R.Result;
   --  Gamma(a) / Gamma(x) without overflow of the parts. Units: none.
   --  Errors: Invalid_Input "a" then "x" unless finite and above 0;
   --  No_Value on overflow.

   function Pochhammer (X, N : Real) return R.Result;
   --  (x)_n = Gamma(x + n) / Gamma(x). Units: none.
   --  Errors: Invalid_Input "x" unless finite and above 0; "n" unless
   --  finite and at least 0; No_Value on overflow.

   function Ln_Pochhammer (X, N : Real) return R.Result;
   --  ln (x)_n. Units: none. Errors: as Pochhammer.

   function Binomial (N, K : Real) return R.Result;
   --  Gamma(n + 1) / (Gamma(k + 1) Gamma(n - k + 1)). Units: none.
   --  Errors: Invalid_Input "n" or "k" when not finite or out of the
   --  domain n > -1, k > -1, n - k > -1; No_Value on overflow.

   function Ln_Binomial (N, K : Real) return R.Result;
   --  ln of Binomial. Units: none. Errors: as Binomial.

end Ricemath_Special.Gamma_Ratio;
