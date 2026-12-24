--  Measured numbers: a value with a standard deviation. Ada port of the
--  uncertain calls. The plain functions of this library do not change; use
--  this package only when an input carries an uncertainty.
--
--  The value of a result has the same bits as the plain result. The
--  standard deviation and the gradient come from the C functions with the
--  ending _propagate, linked from the library ricemath_special_capi.

with Ricemath_Special.Gamma;
with Ricemath_Special.Beta;
with Ricemath_Special.Erfcx;
with Ricemath_Special.Incomplete_Beta;
with Ricemath_Special.Incomplete_Gamma;
with Ricemath_Special.Beta_Inc_Inv;
with Ricemath_Special.Gamma_Inv;
with Ricemath_Special.Gamma_Ratio;
with Ricemath_Special.Polygamma;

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
   --  Count is the number of inputs; Gradient (1 .. Count) holds the partial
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
   --  Measured form of the plain Beta: one Measured for each input, in the plain order.

   function Ln_Beta (A, B : Measured) return Result;
   --  Measured form of the plain Ln_Beta: one Measured for each input, in the plain order.

   function Beta_Inc_Inv (A, B, P : Measured) return Result;
   --  Measured form of the plain Beta_Inc_Inv: one Measured for each input, in the plain order.

   function Erf (X : Measured) return Result;
   --  Measured form of the plain Erf: one Measured for each input, in the plain order.

   function Erfc (X : Measured) return Result;
   --  Measured form of the plain Erfc: one Measured for each input, in the plain order.

   function Erfcx (X : Measured) return Result;
   --  Measured form of the plain Erfcx: one Measured for each input, in the plain order.

   function Dawson (X : Measured) return Result;
   --  Measured form of the plain Dawson: one Measured for each input, in the plain order.

   function Gamma (X : Measured) return Result;
   --  Measured form of the plain Gamma: one Measured for each input, in the plain order.

   function Ln_Gamma (X : Measured) return Result;
   --  Measured form of the plain Ln_Gamma: one Measured for each input, in the plain order.

   function Gamma_P_Inv (A, P : Measured) return Result;
   --  Measured form of the plain Gamma_P_Inv: one Measured for each input, in the plain order.

   function Gamma_Q_Inv (A, Q : Measured) return Result;
   --  Measured form of the plain Gamma_Q_Inv: one Measured for each input, in the plain order.

   function Gamma_Ratio (A, B : Measured) return Result;
   --  Measured form of the plain Gamma_Ratio: one Measured for each input, in the plain order.

   function Pochhammer (X, N : Measured) return Result;
   --  Measured form of the plain Pochhammer: one Measured for each input, in the plain order.

   function Beta_Inc (A, B, X : Measured) return Result;
   --  Measured form of the plain Beta_Inc: one Measured for each input, in the plain order.

   function Gamma_P (A, X : Measured) return Result;
   --  Measured form of the plain Gamma_P: one Measured for each input, in the plain order.

   function Gamma_Q (A, X : Measured) return Result;
   --  Measured form of the plain Gamma_Q: one Measured for each input, in the plain order.

   function Digamma (X : Measured) return Result;
   --  Measured form of the plain Digamma: one Measured for each input, in the plain order.

   function Trigamma (X : Measured) return Result;
   --  Measured form of the plain Trigamma: one Measured for each input, in the plain order.

end Ricemath_Special.Uncertain;
