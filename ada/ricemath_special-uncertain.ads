--  Measured numbers: a value with a standard deviation. Ada port of the
--  uncertain calls. The plain functions of this library do not change; use
--  this package only when an input carries an uncertainty.
--
--  The value of a result has the same bits as the plain result. The
--  standard deviation and, where available, the gradient come from C with the
--  ending _propagate, linked from the library ricemath_special_capi.

generic
   type Real is digits <>;
package Ricemath_Special.Uncertain with
    SPARK_Mode => Off
    --  SPARK_Mode Off: float arithmetic and foreign calls.
is

   type Measured is record
      Value   : Real;
      Std_Dev : Real;
   end record;
   --  One input: the nominal value and its standard deviation.
   --  Std_Dev 0 means an exact input.

   type Note_Kind is (None, Near_Limit, Unavailable);

   type Note is record
      Kind   : Note_Kind := None;
      Input  : Text;
      Reason : Text;
   end record;
   --  Near_Limit names the input (Input) whose nominal value +/- 2 standard
   --  deviations leaves its range, or is empty for a seam. Unavailable holds
   --  the reason. A note is not a failure.

   function Image (Item : Note) return String;
   --  The empty text, "near_limit: <input>" or "unavailable: <reason>".

   Max_Inputs : constant := 3;

   type Gradient_Array is array (1 .. Max_Inputs) of Real;

   type Measured_Result is record
      Count    : Natural := 0;
      Gradient : Gradient_Array := [others => 0.0];
      Note     : Uncertain.Note;
      Number   : Real := 0.0;
      Spread   : Real := 0.0;
   end record;
   --  Bessel calls use the C _u forms and return Count = 0 (no gradient).
   --  Otherwise Count is the number of inputs; Gradient (1 .. Count) holds
   --  the partial
   --  derivatives of the value in input order. Read the value and the
   --  deviation with Value and Std_Dev, not through Number and Spread.

   Unavailable_Output : exception;
   --  Raised by Value and Std_Dev when the Note of the output is Unavailable.

   function Value (Item : Measured_Result) return Real;
   function Std_Dev (Item : Measured_Result) return Real;

   function Image (Item : Measured_Result) return String;
   --  The value, "+/-", the deviation and the note, or the note alone.

   type Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Item : Measured_Result;

         when False =>
            Failure : Error;
      end case;
   end record;
   --  The result of an uncertain call: a measured result (also when it has
   --  a note) or an error. A bad Std_Dev gives Invalid_Input with Name
   --  "std_dev".

   function Beta (A, B : Measured) return Result;
   --  Measured form of the plain Beta.

   function Ln_Beta (A, B : Measured) return Result;
   --  Measured form of the plain Ln_Beta.

   function Beta_Inc_Inv (A, B, P : Measured) return Result;
   --  Measured form of the plain Beta_Inc_Inv.

   function Erf (X : Measured) return Result;
   --  Measured form of the plain Erf.

   function Erfc (X : Measured) return Result;
   --  Measured form of the plain Erfc.

   function Erfcx (X : Measured) return Result;
   --  Measured form of the plain Erfcx.

   function Dawson (X : Measured) return Result;
   --  Measured form of the plain Dawson.

   function Gamma (X : Measured) return Result;
   --  Measured form of the plain Gamma.

   function Ln_Gamma (X : Measured) return Result;
   --  Measured form of the plain Ln_Gamma.

   function Gamma_P_Inv (A, P : Measured) return Result;
   --  Measured form of the plain Gamma_P_Inv.

   function Gamma_Q_Inv (A, Q : Measured) return Result;
   --  Measured form of the plain Gamma_Q_Inv.

   function Gamma_Ratio (A, B : Measured) return Result;
   --  Measured form of the plain Gamma_Ratio.

   function Pochhammer (X, N : Measured) return Result;
   --  Measured form of the plain Pochhammer.

   function Beta_Inc (A, B, X : Measured) return Result;
   --  Measured form of the plain Beta_Inc.

   function Gamma_P (A, X : Measured) return Result;
   --  Measured form of the plain Gamma_P.

   function Gamma_Q (A, X : Measured) return Result;
   --  Measured form of the plain Gamma_Q.

   function Digamma (X : Measured) return Result;
   --  Measured form of the plain Digamma.

   function Trigamma (X : Measured) return Result;
   --  Measured form of the plain Trigamma.

   function Erf_Inv (Q : Measured) return Result;
   --  Measured form of the plain Erf_Inv.

   function Erfc_Inv (Q : Measured) return Result;
   --  Measured form of the plain Erfc_Inv.

   function Normal_Quantile (P : Measured) return Result;
   --  Measured form of the plain Normal_Quantile.

   function Normal_Quantile_Upper (Q : Measured) return Result;
   --  Measured form of the plain Normal_Quantile_Upper.

   function Ln_Normal_Quantile (LN_P : Measured) return Result;
   --  Measured form of the plain Ln_Normal_Quantile.

   function Zeta (S : Measured) return Result;
   --  Measured form of the plain Zeta.

   function Zetac (S : Measured) return Result;
   --  Measured form of the plain Zetac.

   function Dilog (X : Measured) return Result;
   --  Measured form of the plain Dilog.

   function Dirichlet_Eta (S : Measured) return Result;
   --  Measured form of the plain Dirichlet_Eta.

   function Struve_H0 (X : Measured) return Result;
   --  Measured form of the plain Struve_H0.

   function Struve_H1 (X : Measured) return Result;
   --  Measured form of the plain Struve_H1.

   function Struve_L0 (X : Measured) return Result;
   --  Measured form of the plain Struve_L0.

   function Struve_L1 (X : Measured) return Result;
   --  Measured form of the plain Struve_L1.

   function Hurwitz_Zeta (S, Q : Measured) return Result;
   --  Measured form of the plain Hurwitz_Zeta.

   function Erfi (X : Measured) return Result;
   --  Measured form of the plain Erfi.

   function Ln_Erfc (X : Measured) return Result;
   --  Measured form of the plain Ln_Erfc.

   function Normal_Cdf (X : Measured) return Result;
   --  Measured form of the plain Normal_Cdf.

   function Ln_Normal_Cdf (X : Measured) return Result;
   --  Measured form of the plain Ln_Normal_Cdf.

   function Ln_Pochhammer (X, N : Measured) return Result;
   --  Measured form of the plain Ln_Pochhammer.

   function Binomial (N, K : Measured) return Result;
   --  Measured form of the plain Binomial.

   function Ln_Binomial (N, K : Measured) return Result;
   --  Measured form of the plain Ln_Binomial.

   function Beta_Inc_C (A, B, X : Measured) return Result;
   --  Measured form of the plain Beta_Inc_C.

   function Student_T_Cdf (Df, T : Measured) return Result;
   --  Measured form of the plain Student_T_Cdf.

   function F_Cdf (D1, D2, X : Measured) return Result;
   --  Measured form of the plain F_Cdf.

   function F_Sf (D1, D2, X : Measured) return Result;
   --  Measured form of the plain F_Sf.

   function Expint_E1 (X : Measured) return Result;
   --  Measured form of the plain Expint_E1.

   function Expint_En (N : Natural; X : Measured) return Result;
   --  Measured form of the plain Expint_En.

   function Polygamma (N : Natural; X : Measured) return Result;
   --  Measured form of the plain Polygamma.

   function Binomial_Cdf (K, N : Real; P : Measured) return Result;
   --  Measured form of the plain Binomial_Cdf.

   function Sin_Integral (X : Measured) return Result;
   --  Measured form of the plain Sin_Integral.

   function Cos_Integral (X : Measured) return Result;
   --  Measured form of the plain Cos_Integral.

   function Sinh_Integral (X : Measured) return Result;
   --  Measured form of the plain Sinh_Integral.

   function Cosh_Integral (X : Measured) return Result;
   --  Measured form of the plain Cosh_Integral.

   function Fresnel_C (X : Measured) return Result;
   --  Measured form of the plain Fresnel_C.

   function Fresnel_S (X : Measured) return Result;
   --  Measured form of the plain Fresnel_S.

   function Expint_Ei (X : Measured) return Result;
   --  Measured form of the plain Expint_Ei.

   function Expint_Ei_Scaled (X : Measured) return Result;
   --  Measured form of the plain Expint_Ei_Scaled.

   function Expint_Ein (X : Measured) return Result;
   --  Measured form of the plain Expint_Ein.

   function Log_Integral (X : Measured) return Result;
   --  Measured form of the plain Log_Integral.

   function Log_Integral_Offset (X : Measured) return Result;
   --  Measured form of the plain Log_Integral_Offset.

   function Logit (P : Measured) return Result;
   --  Measured form of the plain Logit.

   function Expit (X : Measured) return Result;
   --  Measured form of the plain Expit.

   function Exprel (X : Measured) return Result;
   --  Measured form of the plain Exprel.

   function Log1pexp (X : Measured) return Result;
   --  Measured form of the plain Log1p_Exp.

   function Sinc (X : Measured) return Result;
   --  Measured form of the plain Sinc.

   function Xlogy (X, Y : Measured) return Result;
   --  Measured form of the plain Xlogy.
   --  Real-order Bessel forms: Nu must have zero deviation. Only X carries
   --  uncertainty. Count is zero because these C calls return no gradient.
   function Bessel_J_Nu (Nu, X : Measured) return Result;

   function Bessel_Y_Nu (Nu, X : Measured) return Result;

   function Bessel_I_Nu (Nu, X : Measured) return Result;

   function Bessel_K_Nu (Nu, X : Measured) return Result;

   function Bessel_I_Nu_Scaled (Nu, X : Measured) return Result;

   function Bessel_K_Nu_Scaled (Nu, X : Measured) return Result;

   function Fermi_Dirac (S, X : Measured) return Result;
   function Bose_Einstein (S, X : Measured) return Result;
   function Hyp1f1 (A, B, X : Measured) return Result;
   --  Hyp1f1 uses the C _u form and has Count = 0 (no gradient).
end Ricemath_Special.Uncertain;
