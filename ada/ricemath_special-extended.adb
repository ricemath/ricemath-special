with Interfaces.C;

package body Ricemath_Special.Extended
  with SPARK_Mode => Off
is
   use Interfaces.C;
   use Ricemath_Special.Uncertain_C;
   type Pair is array (1 .. 2) of double with Convention => C;
   function Failure (Code : Integer; Detail : C_Detail) return Error is
      Field  : constant String := To_Ada (Detail.Field);
      Reason : constant String := To_Ada (Detail.Reason);
   begin
      case Code mod 256 is
         when 1      =>
            return Invalid_Input_Error (Field, Reason);

         when 3      =>
            return No_Convergence_Error (Reason);

         when others =>
            return No_Value_Error (Reason);
      end case;
   end Failure;
   function Finish
     (Code : int; V : double := 0.0; D : C_Detail) return R.Result;
   function Finish
     (Code : int; V : double := 0.0; D : C_Detail) return R.Result is
   begin
      if Code /= 0 then
         return R.Fail (Failure (Integer (Code), D));
      elsif abs V > double (Real'Last) then
         return R.Fail (No_Value_Error ("result does not fit the type"));
      end if;
      return R.Success (Real (V));
   end Finish;
   function C_Fermi_Dirac
     (S, X : double; V : out double; D : out C_Detail) return int
   with Import, Convention => C, External_Name => "rm_special_fermi_dirac";
   function Fermi_Dirac (S, X : Real) return R.Result is
      V    : double := 0.0;
      D    : C_Detail;
      Code : constant int := C_Fermi_Dirac (double (S), double (X), V, D);
   begin
      return Finish (Code, V, D);
   end Fermi_Dirac;
   function C_Bose_Einstein
     (S, X : double; V : out double; D : out C_Detail) return int
   with Import, Convention => C, External_Name => "rm_special_bose_einstein";
   function Bose_Einstein (S, X : Real) return R.Result is
      V    : double := 0.0;
      D    : C_Detail;
      Code : constant int := C_Bose_Einstein (double (S), double (X), V, D);
   begin
      return Finish (Code, V, D);
   end Bose_Einstein;
   function C_Fermi_Dirac_Half
     (X : double; V : out double; D : out C_Detail) return int
   with
     Import,
     Convention    => C,
     External_Name => "rm_special_fermi_dirac_half";
   function Fermi_Dirac_Half (X : Real) return R.Result is
      V    : double := 0.0;
      D    : C_Detail;
      Code : constant int := C_Fermi_Dirac_Half (double (X), V, D);
   begin
      return Finish (Code, V, D);
   end Fermi_Dirac_Half;
   function C_Fermi_Dirac_Minus_Half
     (X : double; V : out double; D : out C_Detail) return int
   with
     Import,
     Convention    => C,
     External_Name => "rm_special_fermi_dirac_minus_half";
   function Fermi_Dirac_Minus_Half (X : Real) return R.Result is
      V    : double := 0.0;
      D    : C_Detail;
      Code : constant int := C_Fermi_Dirac_Minus_Half (double (X), V, D);
   begin
      return Finish (Code, V, D);
   end Fermi_Dirac_Minus_Half;
   function C_Fermi_Dirac_Three_Halves
     (X : double; V : out double; D : out C_Detail) return int
   with
     Import,
     Convention    => C,
     External_Name => "rm_special_fermi_dirac_three_halves";
   function Fermi_Dirac_Three_Halves (X : Real) return R.Result is
      V    : double := 0.0;
      D    : C_Detail;
      Code : constant int := C_Fermi_Dirac_Three_Halves (double (X), V, D);
   begin
      return Finish (Code, V, D);
   end Fermi_Dirac_Three_Halves;
   function C_Hyp1f1
     (A, B, X : double; V : out double; D : out C_Detail) return int
   with Import, Convention => C, External_Name => "rm_special_hyp1f1";
   function Hyp1f1 (A, B, X : Real) return R.Result is
      V    : double := 0.0;
      D    : C_Detail;
      Code : constant int :=
        C_Hyp1f1 (double (A), double (B), double (X), V, D);
   begin
      return Finish (Code, V, D);
   end Hyp1f1;
   function C_Hyp1f1_Regularized
     (A, B, X : double; V : out double; D : out C_Detail) return int
   with
     Import,
     Convention    => C,
     External_Name => "rm_special_hyp1f1_regularized";
   function Hyp1f1_Regularized (A, B, X : Real) return R.Result is
      V    : double := 0.0;
      D    : C_Detail;
      Code : constant int :=
        C_Hyp1f1_Regularized (double (A), double (B), double (X), V, D);
   begin
      return Finish (Code, V, D);
   end Hyp1f1_Regularized;
   function C_Faddeeva_W
     (Re, Im : double; V : out Pair; D : out C_Detail) return int
   with Import, Convention => C, External_Name => "rm_special_faddeeva_w";
   function Faddeeva_W (Re, Im : Real) return Complex_Result is
      V    : Pair := [others => 0.0];
      D    : C_Detail;
      Code : constant int := C_Faddeeva_W (double (Re), double (Im), V, D);
   begin
      if Code /= 0 then
         return (Ok => False, Failure => Failure (Integer (Code), D));
      elsif abs V (1) > double (Real'Last)
        or else abs V (2) > double (Real'Last)
      then
         return
           (Ok      => False,
            Failure => No_Value_Error ("result does not fit the type"));
      end if;
      return (Ok => True, Re => Real (V (1)), Im => Real (V (2)));
   end Faddeeva_W;
   function C_Erf_Complex
     (Re, Im : double; V : out Pair; D : out C_Detail) return int
   with Import, Convention => C, External_Name => "rm_special_erf_complex";
   function Erf_Complex (Re, Im : Real) return Complex_Result is
      V    : Pair := [others => 0.0];
      D    : C_Detail;
      Code : constant int := C_Erf_Complex (double (Re), double (Im), V, D);
   begin
      if Code /= 0 then
         return (Ok => False, Failure => Failure (Integer (Code), D));
      elsif abs V (1) > double (Real'Last)
        or else abs V (2) > double (Real'Last)
      then
         return
           (Ok      => False,
            Failure => No_Value_Error ("result does not fit the type"));
      end if;
      return (Ok => True, Re => Real (V (1)), Im => Real (V (2)));
   end Erf_Complex;
   function C_Erfc_Complex
     (Re, Im : double; V : out Pair; D : out C_Detail) return int
   with Import, Convention => C, External_Name => "rm_special_erfc_complex";
   function Erfc_Complex (Re, Im : Real) return Complex_Result is
      V    : Pair := [others => 0.0];
      D    : C_Detail;
      Code : constant int := C_Erfc_Complex (double (Re), double (Im), V, D);
   begin
      if Code /= 0 then
         return (Ok => False, Failure => Failure (Integer (Code), D));
      elsif abs V (1) > double (Real'Last)
        or else abs V (2) > double (Real'Last)
      then
         return
           (Ok      => False,
            Failure => No_Value_Error ("result does not fit the type"));
      end if;
      return (Ok => True, Re => Real (V (1)), Im => Real (V (2)));
   end Erfc_Complex;
   function C_Erfi_Complex
     (Re, Im : double; V : out Pair; D : out C_Detail) return int
   with Import, Convention => C, External_Name => "rm_special_erfi_complex";
   function Erfi_Complex (Re, Im : Real) return Complex_Result is
      V    : Pair := [others => 0.0];
      D    : C_Detail;
      Code : constant int := C_Erfi_Complex (double (Re), double (Im), V, D);
   begin
      if Code /= 0 then
         return (Ok => False, Failure => Failure (Integer (Code), D));
      elsif abs V (1) > double (Real'Last)
        or else abs V (2) > double (Real'Last)
      then
         return
           (Ok      => False,
            Failure => No_Value_Error ("result does not fit the type"));
      end if;
      return (Ok => True, Re => Real (V (1)), Im => Real (V (2)));
   end Erfi_Complex;
end Ricemath_Special.Extended;
