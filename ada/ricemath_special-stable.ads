generic
   type Real is digits <>;
package Ricemath_Special.Stable with SPARK_Mode => Off is
   --  Float arithmetic and elementary functions use the generic real type.
   --  Port of src/stable.rs. All arguments are dimensionless, except the
   --  angle of Sinc and Cosm1 (radian) and Sinc_Pi (half turns).
   package R is new Ricemath_Special.Results (Real);

   type Weighted_Sum is record
      Log  : Real;
      Sign : Real;
   end record;
   --  ln|s| and the sign of s: 1, -1, or 0 when s = 0.

   type Real_Array is array (Positive range <>) of Real;

   package Weighted_Results is
      type Result (Ok : Boolean := False) is record
         case Ok is
            when True =>
               Value : Weighted_Sum := (0.0, 0.0);

            when False =>
               Failure : Error;
         end case;
      end record;
   end Weighted_Results;

   function Log1p_Exp (X : Real) return Real;
   --  ln(1 + e^x) without overflow. All x are valid; NaN gives NaN.
   function Log1m_Exp (X : Real) return R.Result;
   --  ln(1 - e^x) for x <= 0; x = 0 gives -infinity.
   --  Errors: Invalid_Input x for NaN or x above 0.
   function Log_Add_Exp (A, B : Real) return Real;
   --  ln(e^a + e^b) without overflow. NaN in gives NaN out.
   function Log_Sub_Exp (A, B : Real) return R.Result;
   --  ln(e^a - e^b) for a >= b; a = b gives -infinity.
   --  Errors: Invalid_Input for NaN, a below b, and a = b = +infinity.
   function Log_Sum_Exp (Xs : Real_Array) return Real;
   --  ln(sum e^x_i). The empty array gives -infinity.
   function Log_Sum_Exp_Weighted
     (Xs, Weights : Real_Array) return Weighted_Results.Result;
   --  ln|s| and the sign of s for s = sum w_i e^(x_i).
   --  Errors: Invalid_Input when the lengths differ or a value is NaN.
   function Logit (P : Real) return R.Result;
   --  ln(p / (1 - p)) for 0 <= p <= 1; the ends give -infinity, +infinity.
   --  Errors: Invalid_Input p for NaN or p outside [0, 1].
   function Expit (X : Real) return Real;
   --  The logistic function 1 / (1 + e^-x) without overflow.
   function Log_Expit (X : Real) return Real;
   --  ln(expit(x)).
   function Xlogy (X, Y : Real) return Real;
   --  x ln y, and 0 when x = 0.
   function Xlog1py (X, Y : Real) return Real;
   --  x ln(1 + y), and 0 when x = 0.
   function Entr (X : Real) return Real;
   --  -x ln x for x > 0; 0 for x = 0; -infinity for x < 0.
   function Rel_Entr (X, Y : Real) return Real;
   --  x ln(x / y) for x, y > 0; 0 for x = 0 and y >= 0; else +infinity.
   function Sinc (X : Real) return Real;
   --  sin(x) / x with sinc(0) = 1. x in radian.
   function Sinc_Pi (X : Real) return Real;
   --  sin(pi x) / (pi x) with sinc_pi(0) = 1. x in half turns.
   function Cosm1 (X : Real) return Real;
   --  cos(x) - 1 without cancellation. x in radian.
   function Exprel (X : Real) return Real;
   --  (e^x - 1) / x with exprel(0) = 1.
   function Powm1 (X, Y : Real) return R.Result;
   --  x^y - 1 without cancellation.
   --  Errors: Invalid_Input x for NaN, and for x below 0 with a y that is
   --  not a whole number.
   function Sqrt1pm1 (X : Real) return R.Result;
   --  sqrt(1 + x) - 1 for x >= -1. Errors: Invalid_Input x for NaN, x < -1.
   function Log1pmx (X : Real) return R.Result;
   --  ln(1 + x) - x for x > -1. Errors: Invalid_Input x for NaN, x <= -1.
   function Hypot3 (X, Y, Z : Real) return Real;
   --  sqrt(x^2 + y^2 + z^2) without overflow or underflow.
end Ricemath_Special.Stable;
