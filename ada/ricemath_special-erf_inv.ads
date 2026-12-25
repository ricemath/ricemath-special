--  The inverse error functions and the normal quantiles (Rust module
--  erf_inv), Ada port.

with Ricemath_Special.Erfcx;

generic
   type Real is digits <>;
   with package X is new Ricemath_Special.Erfcx (Real);
package Ricemath_Special.Erf_Inv with
    SPARK_Mode => Off
    --  SPARK_Mode Off: float arithmetic and math functions on a generic type.
is

   package R renames X.R;

   pragma
     Annotate
       (Gnatcheck,
        Exempt_On,
        "Recursive_Subprograms",
        "recursion is one step by the symmetry");
   function Erf_Inv (P : Real) return R.Result;
   pragma Annotate (Gnatcheck, Exempt_Off, "Recursive_Subprograms");
   --  The x with erf(x) = p. Units: none.
   --  Errors: Invalid_Input "p" when p is NaN, infinite or outside [-1, 1];
   --  No_Value at p = -1 or 1; No_Convergence after 100 Newton steps.
   --  p = 0 returns 0.

   pragma
     Annotate
       (Gnatcheck,
        Exempt_On,
        "Recursive_Subprograms",
        "recursion is one step by the symmetry");
   function Erfc_Inv (Q : Real) return R.Result;
   pragma Annotate (Gnatcheck, Exempt_Off, "Recursive_Subprograms");
   --  The x with erfc(x) = q. Units: none.
   --  Errors: Invalid_Input "q" outside [0, 2]; No_Value at q = 0 or 2;
   --  No_Convergence as Erf_Inv. q = 1 returns 0.

   function Normal_Quantile (P : Real) return R.Result;
   --  The x with Phi(x) = p, Phi the standard normal CDF. Units: none.
   --  Errors: Invalid_Input "p" outside [0, 1]; No_Value at p = 0 or 1;
   --  No_Convergence as Erf_Inv.

   function Normal_Quantile_Upper (Q : Real) return R.Result;
   --  The x with 1 - Phi(x) = q. Units: none.
   --  Errors: as Normal_Quantile with "q".

   function Ln_Normal_Quantile (Ln_P : Real) return R.Result;
   --  The x with ln(Phi(x)) = ln_p. Units: ln_p has no unit.
   --  Errors: Invalid_Input "ln_p" when not finite or above 0; No_Value at
   --  ln_p = 0; No_Convergence as Erf_Inv.

end Ricemath_Special.Erf_Inv;
