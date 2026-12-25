with Interfaces.C.Strings;
with System;

package body Ricemath_Special.Uncertain_C
  with SPARK_Mode => Off
is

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
         when F_Beta                  =>
            return P_Beta (A, N, Output, Gradient, Detail);

         when F_Ln_Beta               =>
            return P_Ln_Beta (A, N, Output, Gradient, Detail);

         when F_Beta_Inc_Inv          =>
            return P_Beta_Inc_Inv (A, N, Output, Gradient, Detail);

         when F_Erf                   =>
            return P_Erf (A, N, Output, Gradient, Detail);

         when F_Erfc                  =>
            return P_Erfc (A, N, Output, Gradient, Detail);

         when F_Erfcx                 =>
            return P_Erfcx (A, N, Output, Gradient, Detail);

         when F_Dawson                =>
            return P_Dawson (A, N, Output, Gradient, Detail);

         when F_Gamma                 =>
            return P_Gamma (A, N, Output, Gradient, Detail);

         when F_Ln_Gamma              =>
            return P_Ln_Gamma (A, N, Output, Gradient, Detail);

         when F_Gamma_P_Inv           =>
            return P_Gamma_P_Inv (A, N, Output, Gradient, Detail);

         when F_Gamma_Q_Inv           =>
            return P_Gamma_Q_Inv (A, N, Output, Gradient, Detail);

         when F_Gamma_Ratio           =>
            return P_Gamma_Ratio (A, N, Output, Gradient, Detail);

         when F_Pochhammer            =>
            return P_Pochhammer (A, N, Output, Gradient, Detail);

         when F_Beta_Inc              =>
            return P_Beta_Inc (A, N, Output, Gradient, Detail);

         when F_Gamma_P               =>
            return P_Gamma_P (A, N, Output, Gradient, Detail);

         when F_Gamma_Q               =>
            return P_Gamma_Q (A, N, Output, Gradient, Detail);

         when others =>
            return P_Beta (A, N, Output, Gradient, Detail);
      end case;
   end Call_First;

   function Call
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
            return Call_First (Id, Input, Output, Gradient, Detail);
      end case;
   end Call;

   function Note_Text (Note : Interfaces.C.int) return String is
      function Text_Of
        (Note : Interfaces.C.int) return Interfaces.C.Strings.chars_ptr
      with Import, Convention => C, External_Name => "rm_special_note_text";
   begin
      return Interfaces.C.Strings.Value (Text_Of (Note));
   end Note_Text;

end Ricemath_Special.Uncertain_C;
