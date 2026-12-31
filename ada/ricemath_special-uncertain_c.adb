with Interfaces.C.Strings;
with System;

package body Ricemath_Special.Uncertain_C
  with SPARK_Mode => Off
is

   function P_Fermi_Dirac
     (Input, Corr : System.Address;
      Output      : out C_Out;
      Gradient    : out C_Gradient;
      Detail      : out C_Detail) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_special_fermi_dirac_propagate";
   function P_Bose_Einstein
     (Input, Corr : System.Address;
      Output      : out C_Out;
      Gradient    : out C_Gradient;
      Detail      : out C_Detail) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_special_bose_einstein_propagate";
   function U_Hyp1f1
     (A, B, X : C_Measured; Output : out C_Out; Detail : out C_Detail)
      return Interfaces.C.int
   with Import, Convention => C, External_Name => "rm_special_hyp1f1_u";

   function P_Beta
     (Input    : System.Address;
      Corr     : System.Address;
      Output   : out C_Out;
      Gradient : out C_Gradient;
      Detail   : out C_Detail) return Interfaces.C.int
   with Import, Convention => C, External_Name => "rm_special_beta_propagate";

   function P_Ln_Beta
     (Input    : System.Address;
      Corr     : System.Address;
      Output   : out C_Out;
      Gradient : out C_Gradient;
      Detail   : out C_Detail) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_special_ln_beta_propagate";

   function P_Beta_Inc_Inv
     (Input    : System.Address;
      Corr     : System.Address;
      Output   : out C_Out;
      Gradient : out C_Gradient;
      Detail   : out C_Detail) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_special_beta_inc_inv_propagate";

   function P_Erf
     (Input    : System.Address;
      Corr     : System.Address;
      Output   : out C_Out;
      Gradient : out C_Gradient;
      Detail   : out C_Detail) return Interfaces.C.int
   with Import, Convention => C, External_Name => "rm_special_erf_propagate";

   function P_Erfc
     (Input    : System.Address;
      Corr     : System.Address;
      Output   : out C_Out;
      Gradient : out C_Gradient;
      Detail   : out C_Detail) return Interfaces.C.int
   with Import, Convention => C, External_Name => "rm_special_erfc_propagate";

   function P_Erfcx
     (Input    : System.Address;
      Corr     : System.Address;
      Output   : out C_Out;
      Gradient : out C_Gradient;
      Detail   : out C_Detail) return Interfaces.C.int
   with Import, Convention => C, External_Name => "rm_special_erfcx_propagate";

   function P_Dawson
     (Input    : System.Address;
      Corr     : System.Address;
      Output   : out C_Out;
      Gradient : out C_Gradient;
      Detail   : out C_Detail) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_special_dawson_propagate";

   function P_Gamma
     (Input    : System.Address;
      Corr     : System.Address;
      Output   : out C_Out;
      Gradient : out C_Gradient;
      Detail   : out C_Detail) return Interfaces.C.int
   with Import, Convention => C, External_Name => "rm_special_gamma_propagate";

   function P_Ln_Gamma
     (Input    : System.Address;
      Corr     : System.Address;
      Output   : out C_Out;
      Gradient : out C_Gradient;
      Detail   : out C_Detail) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_special_ln_gamma_propagate";

   function P_Gamma_P_Inv
     (Input    : System.Address;
      Corr     : System.Address;
      Output   : out C_Out;
      Gradient : out C_Gradient;
      Detail   : out C_Detail) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_special_gamma_p_inv_propagate";

   function P_Gamma_Q_Inv
     (Input    : System.Address;
      Corr     : System.Address;
      Output   : out C_Out;
      Gradient : out C_Gradient;
      Detail   : out C_Detail) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_special_gamma_q_inv_propagate";

   function P_Gamma_Ratio
     (Input    : System.Address;
      Corr     : System.Address;
      Output   : out C_Out;
      Gradient : out C_Gradient;
      Detail   : out C_Detail) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_special_gamma_ratio_propagate";

   function P_Pochhammer
     (Input    : System.Address;
      Corr     : System.Address;
      Output   : out C_Out;
      Gradient : out C_Gradient;
      Detail   : out C_Detail) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_special_pochhammer_propagate";

   function P_Beta_Inc
     (Input    : System.Address;
      Corr     : System.Address;
      Output   : out C_Out;
      Gradient : out C_Gradient;
      Detail   : out C_Detail) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_special_beta_inc_propagate";

   function P_Gamma_P
     (Input    : System.Address;
      Corr     : System.Address;
      Output   : out C_Out;
      Gradient : out C_Gradient;
      Detail   : out C_Detail) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_special_gamma_p_propagate";

   function P_Gamma_Q
     (Input    : System.Address;
      Corr     : System.Address;
      Output   : out C_Out;
      Gradient : out C_Gradient;
      Detail   : out C_Detail) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_special_gamma_q_propagate";

   function P_Digamma
     (Input    : System.Address;
      Corr     : System.Address;
      Output   : out C_Out;
      Gradient : out C_Gradient;
      Detail   : out C_Detail) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_special_digamma_propagate";

   function P_Trigamma
     (Input    : System.Address;
      Corr     : System.Address;
      Output   : out C_Out;
      Gradient : out C_Gradient;
      Detail   : out C_Detail) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_special_trigamma_propagate";

   function P_Erf_Inv
     (Input    : System.Address;
      Corr     : System.Address;
      Output   : out C_Out;
      Gradient : out C_Gradient;
      Detail   : out C_Detail) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_special_erf_inv_propagate";

   function P_Erfc_Inv
     (Input    : System.Address;
      Corr     : System.Address;
      Output   : out C_Out;
      Gradient : out C_Gradient;
      Detail   : out C_Detail) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_special_erfc_inv_propagate";

   function P_Normal_Quantile
     (Input    : System.Address;
      Corr     : System.Address;
      Output   : out C_Out;
      Gradient : out C_Gradient;
      Detail   : out C_Detail) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_special_normal_quantile_propagate";

   function P_Normal_Quantile_Upper
     (Input    : System.Address;
      Corr     : System.Address;
      Output   : out C_Out;
      Gradient : out C_Gradient;
      Detail   : out C_Detail) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_special_normal_quantile_upper_propagate";

   function P_Ln_Normal_Quantile
     (Input    : System.Address;
      Corr     : System.Address;
      Output   : out C_Out;
      Gradient : out C_Gradient;
      Detail   : out C_Detail) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_special_ln_normal_quantile_propagate";

   function P_Zeta
     (Input    : System.Address;
      Corr     : System.Address;
      Output   : out C_Out;
      Gradient : out C_Gradient;
      Detail   : out C_Detail) return Interfaces.C.int
   with Import, Convention => C, External_Name => "rm_special_zeta_propagate";

   function P_Zetac
     (Input    : System.Address;
      Corr     : System.Address;
      Output   : out C_Out;
      Gradient : out C_Gradient;
      Detail   : out C_Detail) return Interfaces.C.int
   with Import, Convention => C, External_Name => "rm_special_zetac_propagate";

   function P_Dilog
     (Input    : System.Address;
      Corr     : System.Address;
      Output   : out C_Out;
      Gradient : out C_Gradient;
      Detail   : out C_Detail) return Interfaces.C.int
   with Import, Convention => C, External_Name => "rm_special_dilog_propagate";

   function P_Dirichlet_Eta
     (Input    : System.Address;
      Corr     : System.Address;
      Output   : out C_Out;
      Gradient : out C_Gradient;
      Detail   : out C_Detail) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_special_dirichlet_eta_propagate";

   function P_Struve_H0
     (Input    : System.Address;
      Corr     : System.Address;
      Output   : out C_Out;
      Gradient : out C_Gradient;
      Detail   : out C_Detail) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_special_struve_h0_propagate";

   function P_Struve_H1
     (Input    : System.Address;
      Corr     : System.Address;
      Output   : out C_Out;
      Gradient : out C_Gradient;
      Detail   : out C_Detail) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_special_struve_h1_propagate";

   function P_Struve_L0
     (Input    : System.Address;
      Corr     : System.Address;
      Output   : out C_Out;
      Gradient : out C_Gradient;
      Detail   : out C_Detail) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_special_struve_l0_propagate";

   function P_Struve_L1
     (Input    : System.Address;
      Corr     : System.Address;
      Output   : out C_Out;
      Gradient : out C_Gradient;
      Detail   : out C_Detail) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_special_struve_l1_propagate";

   function P_Hurwitz_Zeta
     (Input    : System.Address;
      Corr     : System.Address;
      Output   : out C_Out;
      Gradient : out C_Gradient;
      Detail   : out C_Detail) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_special_hurwitz_zeta_propagate";

   function P_Sin_Integral
     (Input    : System.Address;
      Corr     : System.Address;
      Output   : out C_Out;
      Gradient : out C_Gradient;
      Detail   : out C_Detail) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_special_sin_integral_propagate";

   function P_Cos_Integral
     (Input    : System.Address;
      Corr     : System.Address;
      Output   : out C_Out;
      Gradient : out C_Gradient;
      Detail   : out C_Detail) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_special_cos_integral_propagate";

   function P_Sinh_Integral
     (Input    : System.Address;
      Corr     : System.Address;
      Output   : out C_Out;
      Gradient : out C_Gradient;
      Detail   : out C_Detail) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_special_sinh_integral_propagate";

   function P_Cosh_Integral
     (Input    : System.Address;
      Corr     : System.Address;
      Output   : out C_Out;
      Gradient : out C_Gradient;
      Detail   : out C_Detail) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_special_cosh_integral_propagate";

   function P_Fresnel_C
     (Input    : System.Address;
      Corr     : System.Address;
      Output   : out C_Out;
      Gradient : out C_Gradient;
      Detail   : out C_Detail) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_special_fresnel_c_propagate";

   function P_Fresnel_S
     (Input    : System.Address;
      Corr     : System.Address;
      Output   : out C_Out;
      Gradient : out C_Gradient;
      Detail   : out C_Detail) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_special_fresnel_s_propagate";

   function P_Expint_Ei
     (Input    : System.Address;
      Corr     : System.Address;
      Output   : out C_Out;
      Gradient : out C_Gradient;
      Detail   : out C_Detail) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_special_expint_ei_propagate";

   function P_Expint_Ei_Scaled
     (Input    : System.Address;
      Corr     : System.Address;
      Output   : out C_Out;
      Gradient : out C_Gradient;
      Detail   : out C_Detail) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_special_expint_ei_scaled_propagate";

   function P_Expint_Ein
     (Input    : System.Address;
      Corr     : System.Address;
      Output   : out C_Out;
      Gradient : out C_Gradient;
      Detail   : out C_Detail) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_special_expint_ein_propagate";

   function P_Log_Integral
     (Input    : System.Address;
      Corr     : System.Address;
      Output   : out C_Out;
      Gradient : out C_Gradient;
      Detail   : out C_Detail) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_special_log_integral_propagate";

   function P_Log_Integral_Offset
     (Input    : System.Address;
      Corr     : System.Address;
      Output   : out C_Out;
      Gradient : out C_Gradient;
      Detail   : out C_Detail) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_special_log_integral_offset_propagate";

   function P_Logit
     (Input    : System.Address;
      Corr     : System.Address;
      Output   : out C_Out;
      Gradient : out C_Gradient;
      Detail   : out C_Detail) return Interfaces.C.int
   with Import, Convention => C, External_Name => "rm_special_logit_propagate";

   function P_Expit
     (Input    : System.Address;
      Corr     : System.Address;
      Output   : out C_Out;
      Gradient : out C_Gradient;
      Detail   : out C_Detail) return Interfaces.C.int
   with Import, Convention => C, External_Name => "rm_special_expit_propagate";

   function P_Exprel
     (Input    : System.Address;
      Corr     : System.Address;
      Output   : out C_Out;
      Gradient : out C_Gradient;
      Detail   : out C_Detail) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_special_exprel_propagate";

   function P_Log1pexp
     (Input    : System.Address;
      Corr     : System.Address;
      Output   : out C_Out;
      Gradient : out C_Gradient;
      Detail   : out C_Detail) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_special_log1pexp_propagate";

   function P_Sinc
     (Input    : System.Address;
      Corr     : System.Address;
      Output   : out C_Out;
      Gradient : out C_Gradient;
      Detail   : out C_Detail) return Interfaces.C.int
   with Import, Convention => C, External_Name => "rm_special_sinc_propagate";

   function P_Xlogy
     (Input    : System.Address;
      Corr     : System.Address;
      Output   : out C_Out;
      Gradient : out C_Gradient;
      Detail   : out C_Detail) return Interfaces.C.int
   with Import, Convention => C, External_Name => "rm_special_xlogy_propagate";

   function P_Erfi
     (Input    : System.Address;
      Corr     : System.Address;
      Output   : out C_Out;
      Gradient : out C_Gradient;
      Detail   : out C_Detail) return Interfaces.C.int
   with Import, Convention => C, External_Name => "rm_special_erfi_propagate";

   function P_Ln_Erfc
     (Input    : System.Address;
      Corr     : System.Address;
      Output   : out C_Out;
      Gradient : out C_Gradient;
      Detail   : out C_Detail) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_special_ln_erfc_propagate";

   function P_Normal_Cdf
     (Input    : System.Address;
      Corr     : System.Address;
      Output   : out C_Out;
      Gradient : out C_Gradient;
      Detail   : out C_Detail) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_special_normal_cdf_propagate";

   function P_Ln_Normal_Cdf
     (Input    : System.Address;
      Corr     : System.Address;
      Output   : out C_Out;
      Gradient : out C_Gradient;
      Detail   : out C_Detail) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_special_ln_normal_cdf_propagate";

   function P_Ln_Pochhammer
     (Input    : System.Address;
      Corr     : System.Address;
      Output   : out C_Out;
      Gradient : out C_Gradient;
      Detail   : out C_Detail) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_special_ln_pochhammer_propagate";

   function P_Binomial
     (Input    : System.Address;
      Corr     : System.Address;
      Output   : out C_Out;
      Gradient : out C_Gradient;
      Detail   : out C_Detail) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_special_binomial_propagate";

   function P_Ln_Binomial
     (Input    : System.Address;
      Corr     : System.Address;
      Output   : out C_Out;
      Gradient : out C_Gradient;
      Detail   : out C_Detail) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_special_ln_binomial_propagate";

   function P_Beta_Inc_C
     (Input    : System.Address;
      Corr     : System.Address;
      Output   : out C_Out;
      Gradient : out C_Gradient;
      Detail   : out C_Detail) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_special_beta_inc_c_propagate";

   function P_Student_T_Cdf
     (Input    : System.Address;
      Corr     : System.Address;
      Output   : out C_Out;
      Gradient : out C_Gradient;
      Detail   : out C_Detail) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_special_student_t_cdf_propagate";

   function P_F_Cdf
     (Input    : System.Address;
      Corr     : System.Address;
      Output   : out C_Out;
      Gradient : out C_Gradient;
      Detail   : out C_Detail) return Interfaces.C.int
   with Import, Convention => C, External_Name => "rm_special_f_cdf_propagate";

   function P_F_Sf
     (Input    : System.Address;
      Corr     : System.Address;
      Output   : out C_Out;
      Gradient : out C_Gradient;
      Detail   : out C_Detail) return Interfaces.C.int
   with Import, Convention => C, External_Name => "rm_special_f_sf_propagate";

   function P_Expint_E1
     (Input    : System.Address;
      Corr     : System.Address;
      Output   : out C_Out;
      Gradient : out C_Gradient;
      Detail   : out C_Detail) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_special_expint_e1_propagate";

   function P_Expint_En
     (N        : Interfaces.C.unsigned;
      Input    : System.Address;
      Corr     : System.Address;
      Output   : out C_Out;
      Gradient : out C_Gradient;
      Detail   : out C_Detail) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_special_expint_en_propagate";

   function P_Polygamma
     (N        : Interfaces.C.unsigned;
      Input    : System.Address;
      Corr     : System.Address;
      Output   : out C_Out;
      Gradient : out C_Gradient;
      Detail   : out C_Detail) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_special_polygamma_propagate";

   function P_Binomial_Cdf
     (K        : Interfaces.C.double;
      N        : Interfaces.C.double;
      Input    : System.Address;
      Corr     : System.Address;
      Output   : out C_Out;
      Gradient : out C_Gradient;
      Detail   : out C_Detail) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_special_binomial_cdf_propagate";

   function Call_First
     (Id       : Function_Id;
      Input    : C_Measured_Array;
      Output   : out C_Out;
      Gradient : out C_Gradient;
      Detail   : out C_Detail) return Interfaces.C.int;
   --  The first half of the dispatch, split to bound the complexity.

   function Call_First
     (Id       : Function_Id;
      Input    : C_Measured_Array;
      Output   : out C_Out;
      Gradient : out C_Gradient;
      Detail   : out C_Detail) return Interfaces.C.int
   is
      A : constant System.Address := Input (Input'First)'Address;
      N : constant System.Address := System.Null_Address;
   begin
      case Id is
         when F_Beta         =>
            return P_Beta (A, N, Output, Gradient, Detail);

         when F_Ln_Beta      =>
            return P_Ln_Beta (A, N, Output, Gradient, Detail);

         when F_Beta_Inc_Inv =>
            return P_Beta_Inc_Inv (A, N, Output, Gradient, Detail);

         when F_Erf          =>
            return P_Erf (A, N, Output, Gradient, Detail);

         when F_Erfc         =>
            return P_Erfc (A, N, Output, Gradient, Detail);

         when F_Erfcx        =>
            return P_Erfcx (A, N, Output, Gradient, Detail);

         when F_Dawson       =>
            return P_Dawson (A, N, Output, Gradient, Detail);

         when F_Gamma        =>
            return P_Gamma (A, N, Output, Gradient, Detail);

         when F_Ln_Gamma     =>
            return P_Ln_Gamma (A, N, Output, Gradient, Detail);

         when F_Gamma_P_Inv  =>
            return P_Gamma_P_Inv (A, N, Output, Gradient, Detail);

         when F_Gamma_Q_Inv  =>
            return P_Gamma_Q_Inv (A, N, Output, Gradient, Detail);

         when F_Gamma_Ratio  =>
            return P_Gamma_Ratio (A, N, Output, Gradient, Detail);

         when F_Pochhammer   =>
            return P_Pochhammer (A, N, Output, Gradient, Detail);

         when F_Beta_Inc     =>
            return P_Beta_Inc (A, N, Output, Gradient, Detail);

         when F_Gamma_P      =>
            return P_Gamma_P (A, N, Output, Gradient, Detail);

         when F_Gamma_Q      =>
            return P_Gamma_Q (A, N, Output, Gradient, Detail);

         when others         =>
            return P_Beta (A, N, Output, Gradient, Detail);
      end case;
   end Call_First;

   function Call_Newer
     (Id       : Function_Id;
      Input    : C_Measured_Array;
      Output   : out C_Out;
      Gradient : out C_Gradient;
      Detail   : out C_Detail) return Interfaces.C.int;
   --  Integral and elementary functions use the same propagation signature.

   function Call_Newer
     (Id       : Function_Id;
      Input    : C_Measured_Array;
      Output   : out C_Out;
      Gradient : out C_Gradient;
      Detail   : out C_Detail) return Interfaces.C.int
   is
      A : constant System.Address := Input (Input'First)'Address;
      N : constant System.Address := System.Null_Address;
   begin
      case Id is
         when F_Sin_Integral        =>
            return P_Sin_Integral (A, N, Output, Gradient, Detail);

         when F_Cos_Integral        =>
            return P_Cos_Integral (A, N, Output, Gradient, Detail);

         when F_Sinh_Integral       =>
            return P_Sinh_Integral (A, N, Output, Gradient, Detail);

         when F_Cosh_Integral       =>
            return P_Cosh_Integral (A, N, Output, Gradient, Detail);

         when F_Fresnel_C           =>
            return P_Fresnel_C (A, N, Output, Gradient, Detail);

         when F_Fresnel_S           =>
            return P_Fresnel_S (A, N, Output, Gradient, Detail);

         when F_Expint_Ei           =>
            return P_Expint_Ei (A, N, Output, Gradient, Detail);

         when F_Expint_Ei_Scaled    =>
            return P_Expint_Ei_Scaled (A, N, Output, Gradient, Detail);

         when F_Expint_Ein          =>
            return P_Expint_Ein (A, N, Output, Gradient, Detail);

         when F_Log_Integral        =>
            return P_Log_Integral (A, N, Output, Gradient, Detail);

         when F_Log_Integral_Offset =>
            return P_Log_Integral_Offset (A, N, Output, Gradient, Detail);

         when F_Logit               =>
            return P_Logit (A, N, Output, Gradient, Detail);

         when F_Expit               =>
            return P_Expit (A, N, Output, Gradient, Detail);

         when F_Exprel              =>
            return P_Exprel (A, N, Output, Gradient, Detail);

         when F_Log1pexp            =>
            return P_Log1pexp (A, N, Output, Gradient, Detail);

         when F_Sinc                =>
            return P_Sinc (A, N, Output, Gradient, Detail);

         when F_Xlogy               =>
            return P_Xlogy (A, N, Output, Gradient, Detail);

         when others                =>
            return Call_First (Id, Input, Output, Gradient, Detail);
      end case;
   end Call_Newer;

   function Call_More
     (Id       : Function_Id;
      Input    : C_Measured_Array;
      Output   : out C_Out;
      Gradient : out C_Gradient;
      Detail   : out C_Detail;
      Extra_1  : Interfaces.C.double;
      Extra_2  : Interfaces.C.double) return Interfaces.C.int;
   --  The dispatch of the later functions, split to bound the complexity.

   function Call_More
     (Id       : Function_Id;
      Input    : C_Measured_Array;
      Output   : out C_Out;
      Gradient : out C_Gradient;
      Detail   : out C_Detail;
      Extra_1  : Interfaces.C.double;
      Extra_2  : Interfaces.C.double) return Interfaces.C.int
   is
      A : constant System.Address := Input (Input'First)'Address;
      N : constant System.Address := System.Null_Address;
   begin
      case Id is
         when F_Fermi_Dirac   =>
            return P_Fermi_Dirac (A, N, Output, Gradient, Detail);

         when F_Bose_Einstein =>
            return P_Bose_Einstein (A, N, Output, Gradient, Detail);

         when F_Hyp1f1        =>
            Gradient := [others => 0.0];
            return U_Hyp1f1 (Input (1), Input (2), Input (3), Output, Detail);

         when F_Erfi          =>
            return P_Erfi (A, N, Output, Gradient, Detail);

         when F_Ln_Erfc       =>
            return P_Ln_Erfc (A, N, Output, Gradient, Detail);

         when F_Normal_Cdf    =>
            return P_Normal_Cdf (A, N, Output, Gradient, Detail);

         when F_Ln_Normal_Cdf =>
            return P_Ln_Normal_Cdf (A, N, Output, Gradient, Detail);

         when F_Ln_Pochhammer =>
            return P_Ln_Pochhammer (A, N, Output, Gradient, Detail);

         when F_Binomial      =>
            return P_Binomial (A, N, Output, Gradient, Detail);

         when F_Ln_Binomial   =>
            return P_Ln_Binomial (A, N, Output, Gradient, Detail);

         when F_Beta_Inc_C    =>
            return P_Beta_Inc_C (A, N, Output, Gradient, Detail);

         when F_Student_T_Cdf =>
            return P_Student_T_Cdf (A, N, Output, Gradient, Detail);

         when F_F_Cdf         =>
            return P_F_Cdf (A, N, Output, Gradient, Detail);

         when F_F_Sf          =>
            return P_F_Sf (A, N, Output, Gradient, Detail);

         when F_Expint_E1     =>
            return P_Expint_E1 (A, N, Output, Gradient, Detail);

         when F_Expint_En     =>
            return
              P_Expint_En
                (Interfaces.C.unsigned (Extra_1),
                 A,
                 N,
                 Output,
                 Gradient,
                 Detail);

         when F_Polygamma     =>
            return
              P_Polygamma
                (Interfaces.C.unsigned (Extra_1),
                 A,
                 N,
                 Output,
                 Gradient,
                 Detail);

         when F_Binomial_Cdf  =>
            return
              P_Binomial_Cdf
                (Extra_1, Extra_2, A, N, Output, Gradient, Detail);

         when others          =>
            return Call_Newer (Id, Input, Output, Gradient, Detail);
      end case;
   end Call_More;

   function Call
     (Id       : Function_Id;
      Input    : C_Measured_Array;
      Output   : out C_Out;
      Gradient : out C_Gradient;
      Detail   : out C_Detail;
      Extra_1  : Interfaces.C.double := 0.0;
      Extra_2  : Interfaces.C.double := 0.0) return Interfaces.C.int
   is
      A : constant System.Address := Input (Input'First)'Address;
      N : constant System.Address := System.Null_Address;
   begin
      case Id is
         when F_Digamma               =>
            return P_Digamma (A, N, Output, Gradient, Detail);

         when F_Trigamma              =>
            return P_Trigamma (A, N, Output, Gradient, Detail);

         when F_Erf_Inv               =>
            return P_Erf_Inv (A, N, Output, Gradient, Detail);

         when F_Erfc_Inv              =>
            return P_Erfc_Inv (A, N, Output, Gradient, Detail);

         when F_Normal_Quantile       =>
            return P_Normal_Quantile (A, N, Output, Gradient, Detail);

         when F_Normal_Quantile_Upper =>
            return P_Normal_Quantile_Upper (A, N, Output, Gradient, Detail);

         when F_Ln_Normal_Quantile    =>
            return P_Ln_Normal_Quantile (A, N, Output, Gradient, Detail);

         when F_Zeta                  =>
            return P_Zeta (A, N, Output, Gradient, Detail);

         when F_Zetac                 =>
            return P_Zetac (A, N, Output, Gradient, Detail);

         when F_Dilog                 =>
            return P_Dilog (A, N, Output, Gradient, Detail);

         when F_Dirichlet_Eta         =>
            return P_Dirichlet_Eta (A, N, Output, Gradient, Detail);

         when F_Struve_H0             =>
            return P_Struve_H0 (A, N, Output, Gradient, Detail);

         when F_Struve_H1             =>
            return P_Struve_H1 (A, N, Output, Gradient, Detail);

         when F_Struve_L0             =>
            return P_Struve_L0 (A, N, Output, Gradient, Detail);

         when F_Struve_L1             =>
            return P_Struve_L1 (A, N, Output, Gradient, Detail);

         when F_Hurwitz_Zeta          =>
            return P_Hurwitz_Zeta (A, N, Output, Gradient, Detail);

         when others                  =>
            return
              Call_More
                (Id, Input, Output, Gradient, Detail, Extra_1, Extra_2);
      end case;
   end Call;

   function U_Bessel_J_Nu
     (Nu, X : C_Measured; Output : out C_Out; Detail : out C_Detail)
      return Interfaces.C.int
   with Import, Convention => C, External_Name => "rm_special_bessel_j_nu_u";

   function U_Bessel_Y_Nu
     (Nu, X : C_Measured; Output : out C_Out; Detail : out C_Detail)
      return Interfaces.C.int
   with Import, Convention => C, External_Name => "rm_special_bessel_y_nu_u";

   function U_Bessel_I_Nu
     (Nu, X : C_Measured; Output : out C_Out; Detail : out C_Detail)
      return Interfaces.C.int
   with Import, Convention => C, External_Name => "rm_special_bessel_i_nu_u";

   function U_Bessel_K_Nu
     (Nu, X : C_Measured; Output : out C_Out; Detail : out C_Detail)
      return Interfaces.C.int
   with Import, Convention => C, External_Name => "rm_special_bessel_k_nu_u";

   function U_Bessel_I_Nu_Scaled
     (Nu, X : C_Measured; Output : out C_Out; Detail : out C_Detail)
      return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_special_bessel_i_nu_scaled_u";

   function U_Bessel_K_Nu_Scaled
     (Nu, X : C_Measured; Output : out C_Out; Detail : out C_Detail)
      return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_special_bessel_k_nu_scaled_u";

   function Call_Bessel
     (Id     : Bessel_Id;
      Nu, X  : C_Measured;
      Output : out C_Out;
      Detail : out C_Detail) return Interfaces.C.int is
   begin
      case Id is
         when F_Bessel_J_Nu        =>
            return U_Bessel_J_Nu (Nu, X, Output, Detail);

         when F_Bessel_Y_Nu        =>
            return U_Bessel_Y_Nu (Nu, X, Output, Detail);

         when F_Bessel_I_Nu        =>
            return U_Bessel_I_Nu (Nu, X, Output, Detail);

         when F_Bessel_K_Nu        =>
            return U_Bessel_K_Nu (Nu, X, Output, Detail);

         when F_Bessel_I_Nu_Scaled =>
            return U_Bessel_I_Nu_Scaled (Nu, X, Output, Detail);

         when F_Bessel_K_Nu_Scaled =>
            return U_Bessel_K_Nu_Scaled (Nu, X, Output, Detail);

      end case;
   end Call_Bessel;

   function Note_Text (Note : Interfaces.C.int) return String is
      function Text_Of
        (Note : Interfaces.C.int) return Interfaces.C.Strings.chars_ptr
      with Import, Convention => C, External_Name => "rm_special_note_text";
   begin
      return Interfaces.C.Strings.Value (Text_Of (Note));
   end Note_Text;

end Ricemath_Special.Uncertain_C;
