--  C-backed special functions. Link ricemath_special_capi as for Uncertain.
--  Computation uses C double; Real selects the Ada input and output type.
with Ricemath_Special.Uncertain_C;

generic
   type Real is digits <>;
package Ricemath_Special.Extended with SPARK_Mode => Off is
   --  Float conversion and foreign calls are not proved.
   package R is new Results (Real);
   function Failure
     (Code : Integer; Detail : Uncertain_C.C_Detail) return Error;
   --  Translate a caller-owned C detail to an Ada error value.
   type Complex_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Re, Im : Real := 0.0;

         when False =>
            Failure : Error;
      end case;
   end record;
   function Fermi_Dirac (S, X : Real) return R.Result;
   function Bose_Einstein (S, X : Real) return R.Result;
   function Fermi_Dirac_Half (X : Real) return R.Result;
   function Fermi_Dirac_Minus_Half (X : Real) return R.Result;
   function Fermi_Dirac_Three_Halves (X : Real) return R.Result;
   function Hyp1f1 (A, B, X : Real) return R.Result;
   function Hyp1f1_Regularized (A, B, X : Real) return R.Result;
   function Faddeeva_W (Re, Im : Real) return Complex_Result;
   function Erf_Complex (Re, Im : Real) return Complex_Result;
   function Erfc_Complex (Re, Im : Real) return Complex_Result;
   function Erfi_Complex (Re, Im : Real) return Complex_Result;
end Ricemath_Special.Extended;
