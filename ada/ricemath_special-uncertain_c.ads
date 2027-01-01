--  Binding of the C functions with the ending _propagate (library
--  ricemath_special_capi). The generic package Ricemath_Special.Uncertain
--  is the user view; this unit holds only the foreign declarations.

with Interfaces.C;

package Ricemath_Special.Uncertain_C
  with
    SPARK_Mode => Off
    --  SPARK_Mode Off: foreign calls through the C boundary.
is

   type Function_Id is
     (F_Beta,
      F_Ln_Beta,
      F_Beta_Inc_Inv,
      F_Erf,
      F_Erfc,
      F_Erfcx,
      F_Dawson,
      F_Gamma,
      F_Ln_Gamma,
      F_Gamma_P_Inv,
      F_Gamma_Q_Inv,
      F_Gamma_Ratio,
      F_Pochhammer,
      F_Beta_Inc,
      F_Gamma_P,
      F_Gamma_Q,
      F_Digamma,
      F_Trigamma,
      F_Erf_Inv,
      F_Erfc_Inv,
      F_Normal_Quantile,
      F_Normal_Quantile_Upper,
      F_Ln_Normal_Quantile,
      F_Zeta,
      F_Zetac,
      F_Dilog,
      F_Dirichlet_Eta,
      F_Struve_H0,
      F_Struve_H1,
      F_Struve_L0,
      F_Struve_L1,
      F_Hurwitz_Zeta,
      F_Erfi,
      F_Ln_Erfc,
      F_Normal_Cdf,
      F_Ln_Normal_Cdf,
      F_Ln_Pochhammer,
      F_Binomial,
      F_Ln_Binomial,
      F_Beta_Inc_C,
      F_Student_T_Cdf,
      F_F_Cdf,
      F_F_Sf,
      F_Expint_E1,
      F_Expint_En,
      F_Polygamma,
      F_Binomial_Cdf,
      F_Sin_Integral,
      F_Cos_Integral,
      F_Sinh_Integral,
      F_Cosh_Integral,
      F_Fresnel_C,
      F_Fresnel_S,
      F_Expint_Ei,
      F_Expint_Ei_Scaled,
      F_Expint_Ein,
      F_Log_Integral,
      F_Log_Integral_Offset,
      F_Logit,
      F_Expit,
      F_Exprel,
      F_Log1pexp,
      F_Sinc,
      F_Xlogy,
      F_Fermi_Dirac,
      F_Bose_Einstein,
      F_Hyp1f1);

   type C_Measured is record
      Value   : Interfaces.C.double;
      Std_Dev : Interfaces.C.double;
   end record
   with Convention => C_Pass_By_Copy;

   type C_Measured_Array is array (Positive range <>) of aliased C_Measured
   with Convention => C;

   type C_Out is record
      Value   : Interfaces.C.double;
      Std_Dev : Interfaces.C.double;
      Note    : Interfaces.C.int;
   end record
   with Convention => C;

   type C_Gradient is array (1 .. 3) of aliased Interfaces.C.double
   with Convention => C;

   type C_Detail is record
      Code           : Interfaces.C.int;
      Set            : Interfaces.C.unsigned;
      Expected       : Interfaces.Unsigned_64;
      Found          : Interfaces.Unsigned_64;
      Index          : Interfaces.Unsigned_64;
      Expected_Value : Interfaces.C.double;
      Found_Value    : Interfaces.C.double;
      Field          : Interfaces.C.char_array (0 .. 31);
      Reason         : Interfaces.C.char_array (0 .. 127);
   end record
   with Convention => C;

   function Call
     (Id       : Function_Id;
      Input    : C_Measured_Array;
      Output   : out C_Out;
      Gradient : out C_Gradient;
      Detail   : out C_Detail;
      Extra_1  : Interfaces.C.double := 0.0;
      Extra_2  : Interfaces.C.double := 0.0) return Interfaces.C.int;
   --  Extra_1 and Extra_2 hold the exact leading arguments of polygamma,
   --  expint_en and binomial_cdf. Calls rm_special_<name>_propagate with
   --  independent inputs.
   --  Returns the status of the C function (0 is success).

   type Bessel_Id is
     (F_Bessel_J_Nu,
      F_Bessel_Y_Nu,
      F_Bessel_I_Nu,
      F_Bessel_K_Nu,
      F_Bessel_I_Nu_Scaled,
      F_Bessel_K_Nu_Scaled);

   function Call_Bessel
     (Id     : Bessel_Id;
      Nu, X  : C_Measured;
      Output : out C_Out;
      Detail : out C_Detail) return Interfaces.C.int;
   --  Calls the measured-only _u forms; order must have zero deviation.

   function Note_Text (Note : Interfaces.C.int) return String;
   --  The static text of rm_special_note_text.

end Ricemath_Special.Uncertain_C;
