--  Bessel functions of order 0 and 1: J, Y, I, K and the scaled forms
--  (Rust module bessel), Ada port.

generic
   type Real is digits <>;
package Ricemath_Special.Bessel with
    SPARK_Mode => Off
    --  SPARK_Mode Off: float arithmetic and math functions on a generic type.
is

   package R is new Results (Real);

   function Bessel_J0 (X : Real) return R.Result;
   --  J0(x). Units: dimensionless.
   --  Errors: Invalid_Input "x" when x is NaN or infinite;
   --  No_Convergence when the asymptotic series does not converge.

   function Bessel_J1 (X : Real) return R.Result;
   --  J1(x). Errors: as Bessel_J0.

   function Bessel_Y0 (X : Real) return R.Result;
   --  Y0(x). Errors: Invalid_Input "x" when x is negative, NaN or infinite;
   --  No_Value when x is 0.

   function Bessel_Y1 (X : Real) return R.Result;
   --  Y1(x). Errors: as Bessel_Y0.

   function Bessel_I0 (X : Real) return R.Result;
   --  I0(x). Errors: Invalid_Input "x" when x is NaN or infinite;
   --  No_Value when the result does not fit the type.

   function Bessel_I1 (X : Real) return R.Result;
   --  I1(x). Errors: as Bessel_I0.

   function Bessel_I0e (X : Real) return R.Result;
   --  exp(-|x|) I0(x). Never overflows. Errors: Invalid_Input "x".

   function Bessel_I1e (X : Real) return R.Result;
   --  exp(-|x|) I1(x). Never overflows. Errors: Invalid_Input "x".

   function Bessel_K0 (X : Real) return R.Result;
   --  K0(x), x > 0. Errors: as Bessel_Y0.

   function Bessel_K1 (X : Real) return R.Result;
   --  K1(x), x > 0. Errors: as Bessel_Y0.

   function Bessel_K0e (X : Real) return R.Result;
   --  exp(x) K0(x), x > 0. Errors: as Bessel_Y0.

   function Bessel_K1e (X : Real) return R.Result;
   --  exp(x) K1(x), x > 0. Errors: as Bessel_Y0.

   function Spherical_Bessel_J (N : Natural; X : Real) return R.Result;
   --  j_n(x), n at most 100000. Errors: Invalid_Input "n" when n is too
   --  large; Invalid_Input "x" when x is NaN or infinite.

   function Spherical_Bessel_Y (N : Natural; X : Real) return R.Result;
   --  y_n(x), x > 0. Errors: Invalid_Input "n"; Invalid_Input "x" when x is
   --  negative, NaN or infinite; No_Value when x is 0.

   type Real_Array is array (Natural range <>) of Real;

   procedure Bessel_J_Fill
     (X : Real; Values : out Real_Array; Status : out R.Result);
   --  Values (Values'First + k) = J_k(x) for each k. At most 100001 values.
   --  Status.Ok is True on success (its Value is 0). Errors: Invalid_Input
   --  "out" for too many values; Invalid_Input "x" when x is not finite.

   procedure Bessel_Y_Fill
     (X : Real; Values : out Real_Array; Status : out R.Result);
   --  Y_k(x), x > 0. Errors: as Bessel_J_Fill, and No_Value when x is 0.

   procedure Bessel_I_Fill
     (X : Real; Values : out Real_Array; Status : out R.Result);
   --  I_k(x). Errors: as Bessel_J_Fill, and No_Value on overflow.

   procedure Bessel_Ie_Fill
     (X : Real; Values : out Real_Array; Status : out R.Result);
   --  exp(-|x|) I_k(x). Errors: as Bessel_J_Fill.

   procedure Bessel_K_Fill
     (X : Real; Values : out Real_Array; Status : out R.Result);
   --  K_k(x), x > 0. Errors: as Bessel_Y_Fill.

   procedure Bessel_Ke_Fill
     (X : Real; Values : out Real_Array; Status : out R.Result);
   --  exp(x) K_k(x), x > 0. Errors: as Bessel_Y_Fill.

   --  Signed integer orders (|N| <= 100000), backed by the C scalar ABI.
   --  Link ricemath_special_capi. Float selects the C f32 entry points.
   function Bessel_Jn (N : Integer; X : Real) return R.Result;
   function Bessel_Yn (N : Integer; X : Real) return R.Result;
   function Bessel_In (N : Integer; X : Real) return R.Result;
   function Bessel_Ine (N : Integer; X : Real) return R.Result;
   function Bessel_Kn (N : Integer; X : Real) return R.Result;
   function Bessel_Kne (N : Integer; X : Real) return R.Result;

end Ricemath_Special.Bessel;
