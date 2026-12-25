--  Fresnel integrals and the sine, cosine, hyperbolic sine and hyperbolic
--  cosine integrals (Rust modules fresnel and trig_integrals), Ada port.

generic
   type Real is digits <>;
package Ricemath_Special.Fresnel_Trig with
    SPARK_Mode => Off
    --  SPARK_Mode Off: float arithmetic and math functions on a generic type.
is

   package R is new Results (Real);

   type Fresnel_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            S, C : Real := 0.0;

         when False =>
            Failure : Error;
      end case;
   end record;
   --  The pair S(x), C(x), or an error.

   type Sin_Cos_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Si, Ci : Real := 0.0;

         when False =>
            Failure : Error;
      end case;
   end record;
   --  The pair Si(x), Ci(x), or an error.

   function Fresnel_C (X : Real) return R.Result;
   --  C(x), the integral of cos(pi t^2 / 2) from 0 to x. Odd.
   --  Units: dimensionless. Errors: Invalid_Input "x" when x is NaN or
   --  infinite.

   function Fresnel_S (X : Real) return R.Result;
   --  S(x), the integral of sin(pi t^2 / 2) from 0 to x. Odd.
   --  Errors: as Fresnel_C.

   function Fresnel (X : Real) return Fresnel_Result;
   --  S(x) and C(x) together. Errors: as Fresnel_C.

   function Fresnel_F (X : Real) return R.Result;
   --  The auxiliary function f(x) of DLMF 7.2.10, for x >= 0.
   --  Errors: Invalid_Input "x" when x is NaN, infinite or negative.

   function Fresnel_G (X : Real) return R.Result;
   --  The auxiliary function g(x) of DLMF 7.2.11, for x >= 0.
   --  Errors: as Fresnel_F.

   function Sin_Integral (X : Real) return R.Result;
   --  Si(x), the integral of sin t / t from 0 to x. Odd.
   --  Errors: Invalid_Input "x" when x is NaN or infinite.

   function Sin_Integral_Si (X : Real) return R.Result;
   --  si(x) = Si(x) - pi/2, without the loss of digits for large x.
   --  Errors: as Sin_Integral.

   function Cos_Integral (X : Real) return R.Result;
   --  Ci(x), for x > 0.
   --  Errors: Invalid_Input "x" when x is NaN, infinite or not above 0.

   function Cos_Integral_Cin (X : Real) return R.Result;
   --  Cin(x) = gamma + ln x - Ci(x). Even; Cin(0) = 0.
   --  Errors: Invalid_Input "x" when x is NaN or infinite.

   function Sinh_Integral (X : Real) return R.Result;
   --  Shi(x). Odd.
   --  Errors: Invalid_Input "x" when x is NaN or infinite; No_Value when
   --  the result is not finite (|x| past about 713).

   function Cosh_Integral (X : Real) return R.Result;
   --  Chi(x), for x > 0.
   --  Errors: Invalid_Input "x" when x is NaN, infinite or not above 0;
   --  No_Value as Sinh_Integral.

   function Sin_Cos_Integral (X : Real) return Sin_Cos_Result;
   --  Si(x) and Ci(x) together, for x > 0. Errors: as Cos_Integral.

   function Trig_Integral_F (X : Real) return R.Result;
   --  The auxiliary function f(x) of DLMF 6.2.17, for x > 0.
   --  Errors: as Cos_Integral.

   function Trig_Integral_G (X : Real) return R.Result;
   --  The auxiliary function g(x) of DLMF 6.2.18, for x > 0.
   --  Errors: as Cos_Integral.

end Ricemath_Special.Fresnel_Trig;
